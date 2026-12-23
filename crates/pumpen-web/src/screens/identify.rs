//! Screen `identify`. Owned by task #40.
//!
//! Scan a machine's QR code or type its number. The core's `identify` decides what the code
//! means; this screen shows the camera, the number field and the outcome:
//!
//! - a known machine opens (intent `Open`) or is handed back to the caller (intent `Pick`),
//! - a copy from another gym or a catalog pre-fill is confirmed and saved with the code linked,
//! - a code nobody knows is linked once, to an existing machine or to a new one made from the
//!   name plate.
//!
//! The screen uses `pumpen-ui` components only (ADR 0010).

use std::cell::RefCell;
use std::rc::Rc;

use super::machine::{measure_at, measure_options};
use super::machines::{GymGroup, MachineRow, group_by_gym, sorted_machines};
use leptos::prelude::*;
use pumpen_core::catalog::{Catalog, CatalogModel};
use pumpen_core::exercise::Exercise;
use pumpen_core::exercise_catalog::match_name;
use pumpen_core::gym::{Gym, order_for_picking};
use pumpen_core::kinds::{ExerciseKind, Measure};
use pumpen_core::machine::{
    Identification, Identifier, Machine, Scanned, identify, link_identifier, new_from_name_plate,
    proposed_name,
};
use pumpen_core::person::validate_name;
use pumpen_core::ports::Repository;
use pumpen_core::quick::{exercise_from_starter, library_exercise};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_core::weights::format_kg;
use pumpen_core::workout::Workout;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::camera::VideoView;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::{Choice, FileInput, TextField, reveal_invalid};
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::menu::{Disclosure, MenuGroup, MenuRow, SplitMenuRow};
use pumpen_ui::sheet::Sheet;
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{IdentifyIntent, Nav, Screen, back, history_back, replace, use_bar};
use crate::platform::camera::ScanSession;
use crate::platform::image::decode_photo;
use crate::platform::zxing::engine;
use crate::state::AppState;

thread_local! {
    static PICKED: RefCell<Option<RecordId>> = const { RefCell::new(None) };
    static NEXT_NAME: RefCell<Option<String>> = const { RefCell::new(None) };
    static NEXT_GYM: RefCell<Option<RecordId>> = const { RefCell::new(None) };
}

/// The gym the next scan works in, from the gym's own machine list. Read once by the identify
/// screen; Home and the gym screens clear it, so a scan started elsewhere never picks it up.
pub fn set_next_gym(gym: Option<RecordId>) {
    NEXT_GYM.with(|g| *g.borrow_mut() = gym);
}

fn take_next_gym() -> Option<RecordId> {
    NEXT_GYM.with(|g| g.borrow_mut().take())
}

/// The name for the next machine the identify screen makes (from the scan submenu). Trimmed;
/// empty means none.
pub fn set_next_machine_name(name: Option<String>) {
    let name = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
    NEXT_NAME.with(|n| *n.borrow_mut() = name);
}

/// The name set by [`set_next_machine_name`], once.
pub fn take_next_machine_name() -> Option<String> {
    NEXT_NAME.with(|n| n.borrow_mut().take())
}

/// The name a new machine gets: `wanted` when it is valid among the machines of its gym, else
/// `generated`. The error is the reason `wanted` was not used.
fn name_for_new_machine(
    wanted: Option<&str>,
    generated: &str,
    gym: &RecordId,
    machines: &[Machine],
) -> (String, Option<String>) {
    let Some(wanted) = wanted else {
        return (generated.to_string(), None);
    };
    let same_gym: Vec<Machine> = machines.iter().filter(|m| &m.gym == gym).cloned().collect();
    match validate_name(wanted, &same_gym, None) {
        Ok(name) => (name, None),
        Err(e) => (
            generated.to_string(),
            Some(format!("The name \"{wanted}\" is not used: {e}.")),
        ),
    }
}

/// The machine the identify screen handed back for intent `Pick`, once. The caller (the plan
/// wizard) reads it when its screen is shown again after the identify screen went back.
#[allow(dead_code)] // Read by the plan wizard (#44).
pub fn take_picked_machine() -> Option<RecordId> {
    PICKED.with(|p| p.borrow_mut().take())
}

/// What the screen shows.
#[derive(Clone)]
enum Step {
    Loading,
    /// More than one gym and no running workout: ask which gym this is.
    PickGym(Vec<(RecordId, String)>),
    Input,
    Scanning,
    Photo,
    /// The list of registered machines, offered for intent `Pick`.
    Registered,
    Confirm(Box<Pending>),
    Link(Identifier),
    /// The form for a new machine that has no code (intent `PickNew`).
    Make,
}

/// A machine offered for confirmation, with the starter exercises of its model when it has none.
#[derive(Clone)]
struct Pending {
    machine: Machine,
    starters: &'static [&'static str],
    /// Names shown in the confirm step.
    exercise_names: Vec<String>,
}

/// Gives a machine that is about to be saved the typed name, when it is valid for its gym.
fn apply_wanted_name(
    machine: &mut Machine,
    wanted: Option<&str>,
    machines: &[Machine],
    error: RwSignal<Option<String>>,
) {
    let (name, problem) = name_for_new_machine(wanted, &machine.name, &machine.gym, machines);
    machine.name = name;
    if problem.is_some() {
        error.set(problem);
    }
}

/// Which gym the identification works in.
#[derive(Debug, Clone, PartialEq, Eq)]
enum GymChoice {
    Chosen(RecordId),
    Ask(Vec<(RecordId, String)>),
    None,
}

/// The gym of the "always the same gym" setting, else the wanted gym (a gym's own scan, or the
/// running workout's) if it is a live gym, else the only
/// gym, else ask.
fn choose_active_gym(
    single_gym: Option<&RecordId>,
    workout_gym: Option<&RecordId>,
    gyms: &[Gym],
) -> GymChoice {
    let ordered = order_for_picking(gyms, None);
    // The setting "always the same gym" wins over everything and is never asked.
    if let Some(id) = single_gym
        && ordered.iter().any(|g| &g.meta.id == id)
    {
        return GymChoice::Chosen(id.clone());
    }
    if let Some(id) = workout_gym
        && ordered.iter().any(|g| &g.meta.id == id)
    {
        return GymChoice::Chosen(id.clone());
    }
    match ordered.as_slice() {
        [] => GymChoice::None,
        [only] => GymChoice::Chosen(only.meta.id.clone()),
        many => GymChoice::Ask(
            many.iter()
                .map(|g| (g.meta.id.clone(), g.name.clone()))
                .collect(),
        ),
    }
}

/// A short description of a weight list: `"10.0 kg to 50.0 kg, 5 steps"`.
fn describe_weights(machine: &Machine) -> String {
    let values = machine.weights.values();
    match (values.first(), values.last()) {
        (Some(first), Some(last)) => format!(
            "{} to {}, {} steps",
            format_kg(*first),
            format_kg(*last),
            values.len()
        ),
        _ => "no weights".to_string(),
    }
}

/// The text shown for an identifier.
fn describe_identifier(identifier: &Identifier) -> String {
    match identifier {
        Identifier::QrText(t) => format!("QR text: {t}"),
        Identifier::Number(n) => format!("Machine number: {n}"),
    }
}

fn store_error(e: impl std::fmt::Display) -> String {
    format!("Could not save: {e}")
}

/// Opens the machine or hands it back, depending on the intent.
fn finish(intent: IdentifyIntent, id: RecordId) {
    match intent {
        IdentifyIntent::Open => replace(Screen::Machine(id)),
        IdentifyIntent::Pick
        | IdentifyIntent::PickRegistered
        | IdentifyIntent::PickScan
        | IdentifyIntent::PickNew => {
            PICKED.with(|p| *p.borrow_mut() = Some(id));
            back();
        }
    }
}

/// The id of the live exercise called `name`, or a new exercise saved under that name.
async fn ensure_exercise(
    state: &AppState,
    name: &str,
    kind: ExerciseKind,
    measure: Measure,
) -> Result<RecordId, String> {
    let repo = state.exercises();
    let existing = repo.list().await.map_err(store_error)?;
    let key = name.trim().to_lowercase();
    if let Some(found) = existing
        .iter()
        .find(|e| e.name.trim().to_lowercase() == key)
    {
        return Ok(found.meta.id.clone());
    }
    let name = validate_name(name, &existing, None).map_err(|e| e.to_string())?;
    let exercise = Exercise {
        meta: RecordMeta::new(
            pumpen_core::ports::IdSource::new_id(&state.ids),
            pumpen_core::ports::Clock::now(&state.clock),
        ),
        name,
        kind,
        measure,
        aliases: Vec::new(),
        muscles: Vec::new(),
        workout_types: Vec::new(),
    };
    repo.put(&exercise).await.map_err(store_error)?;
    Ok(exercise.meta.id)
}

/// The id of the exercise that counts as the starter called `name`, or of a new one made from
/// it and saved.
async fn ensure_starter(state: &AppState, name: &str) -> Result<RecordId, String> {
    let Some(starter) = match_name(name) else {
        return ensure_exercise(state, name, ExerciseKind::Machine, Measure::Weight).await;
    };
    let repo = state.exercises();
    let existing = repo.list().await.map_err(store_error)?;
    if let Some(found) = library_exercise(starter, &existing) {
        return Ok(found.meta.id.clone());
    }
    let exercise = exercise_from_starter(starter, &state.ids, &state.clock);
    repo.put(&exercise).await.map_err(store_error)?;
    Ok(exercise.meta.id)
}

/// Adds `id` unless the list has it.
fn add_once(list: &mut Vec<RecordId>, id: RecordId) {
    if !list.contains(&id) {
        list.push(id);
    }
}

/// Saves the confirmed machine (and the exercises of its model, when it has none).
async fn save_pending(state: &AppState, pending: Pending) -> Result<RecordId, String> {
    let mut machine = pending.machine;
    if machine.exercises.is_empty() {
        for name in pending.starters {
            let id = ensure_starter(state, name).await?;
            add_once(&mut machine.exercises, id);
        }
    }
    state
        .repository::<Machine>()
        .put(&machine)
        .await
        .map_err(store_error)?;
    Ok(machine.meta.id)
}

/// The Identify machine screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let intent = match expect_context::<Nav>().screen().get_untracked() {
        Screen::Identify(intent) => intent,
        _ => IdentifyIntent::Open,
    };
    // Intent `PickRegistered` starts on the list of registered machines, not on scan and type.
    let first_step = move || {
        if intent == IdentifyIntent::PickRegistered {
            Step::Registered
        } else if intent == IdentifyIntent::PickScan {
            Step::Scanning
        } else if intent == IdentifyIntent::PickNew {
            Step::Make
        } else {
            Step::Input
        }
    };
    let wanted_name = take_next_machine_name();
    let wanted_gym = take_next_gym();
    let step = RwSignal::new(Step::Loading);
    let gym: RwSignal<Option<RecordId>> = RwSignal::new(None);
    let gym_name = RwSignal::new(String::new());
    let error: RwSignal<Option<String>> = RwSignal::new(None);
    // Set when the live camera could not start: "Back" in the photo step then leaves the scan
    // instead of retrying the camera in a loop.
    let camera_failed = RwSignal::new(false);
    // Set while the link step shows the list of machines to link to: Back then returns to the
    // two choices instead of leaving the screen.
    let link_pick = RwSignal::new(false);

    let load_state = state.clone();
    leptos::task::spawn_local(async move {
        let gyms = match load_state.gyms().list().await {
            Ok(g) => g,
            Err(e) => {
                error.set(Some(format!("Could not read gyms: {e}")));
                step.set(Step::Input);
                return;
            }
        };
        let workout_gym = match load_state.active_workout.get_untracked() {
            Some(id) => load_state
                .repository::<Workout>()
                .get(&id)
                .await
                .ok()
                .flatten()
                .map(|w| w.gym),
            None => None,
        };
        let single_gym = load_state.single_gym.get_untracked();
        let workout_gym = wanted_gym.or(workout_gym);
        match choose_active_gym(single_gym.as_ref(), workout_gym.as_ref(), &gyms) {
            GymChoice::Chosen(id) => {
                gym_name.set(
                    gyms.iter()
                        .find(|g| g.meta.id == id)
                        .map(|g| g.name.clone())
                        .unwrap_or_default(),
                );
                gym.set(Some(id));
                step.set(first_step());
            }
            GymChoice::Ask(list) => step.set(Step::PickGym(list)),
            GymChoice::None => {
                error.set(Some("Add a gym first.".to_string()));
                step.set(Step::Input);
            }
        }
    });

    let lookup_state = state.clone();
    let lookup_name = wanted_name.clone();
    let lookup = Callback::new(move |scanned: Scanned| {
        let wanted_name = lookup_name.clone();
        let Some(active) = gym.get_untracked() else {
            error.set(Some("Choose a gym first.".to_string()));
            return;
        };
        error.set(None);
        let state = lookup_state.clone();
        leptos::task::spawn_local(async move {
            let machines = match state.repository::<Machine>().list().await {
                Ok(m) => m,
                Err(e) => {
                    error.set(Some(format!("Could not read machines: {e}")));
                    step.set(Step::Input);
                    return;
                }
            };
            let catalog = Catalog::builtin();
            let result = identify(
                &scanned,
                &active,
                &machines,
                catalog,
                &state.ids,
                &state.clock,
            );
            match result {
                Identification::Known(id) => finish(intent, id),
                Identification::CopyFromOtherGym(mut draft) => {
                    apply_wanted_name(&mut draft.machine, wanted_name.as_deref(), &machines, error);
                    let names = exercise_names(&state, &draft.machine).await;
                    step.set(Step::Confirm(Box::new(Pending {
                        machine: draft.machine,
                        starters: &[],
                        exercise_names: names,
                    })));
                }
                Identification::FromCatalog(mut draft) => {
                    apply_wanted_name(&mut draft.machine, wanted_name.as_deref(), &machines, error);
                    let starters = draft
                        .machine
                        .identifiers
                        .iter()
                        .find_map(|i| match i {
                            Identifier::QrText(t) => catalog.find_by_code(t),
                            Identifier::Number(_) => None,
                        })
                        .map_or(&[] as &[_], |m| m.exercises);
                    let names = starters.iter().map(|n| n.to_string()).collect();
                    step.set(Step::Confirm(Box::new(Pending {
                        machine: draft.machine,
                        starters,
                        exercise_names: names,
                    })));
                }
                Identification::LinkOnce => {
                    link_pick.set(false);
                    step.set(Step::Link(
                        match scanned {
                            Scanned::Qr(t) => Identifier::QrText(t),
                            Scanned::Number(n) => Identifier::Number(n),
                        }
                        .normalized(),
                    ));
                }
            }
        });
    });

    let title = match intent {
        IdentifyIntent::Open => "Identify machine",
        IdentifyIntent::PickNew => "New machine",
        _ => "Pick a machine",
    };
    let number = RwSignal::new(String::new());
    // "Look up" on the bar, while the number can be typed.
    // Back returns from the machine list of the link step to its two choices (ADR 0012).
    let bar_back = Signal::derive(move || {
        if step.with(|s| matches!(s, Step::Link(_))) && link_pick.get() {
            Some(BarAction::new(
                "Back",
                Callback::new(move |()| link_pick.set(false)),
            ))
        } else if intent != IdentifyIntent::PickRegistered
            && step.with(|s| matches!(s, Step::Registered))
        {
            Some(BarAction::new(
                "Back",
                Callback::new(move |()| step.set(Step::Input)),
            ))
        } else {
            Some(history_back())
        }
    });
    use_bar(
        bar_back,
        Signal::derive(move || {
            step.with(|s| matches!(s, Step::Input)).then(|| {
                BarAction::new(
                    "Look up",
                    Callback::new(move |()| {
                        let typed = number.get_untracked();
                        if !typed.trim().is_empty() {
                            lookup.run(Scanned::Number(typed));
                        }
                    }),
                )
                .enabled(Signal::derive(move || !number.get().trim().is_empty()))
            })
        }),
    );
    let content_state = state.clone();
    view! {
        <Page scroll=true>
            <Stack>
                <Heading level=1>{title}</Heading>
                {move || {
                    error.get().map(|message| view! { <Banner message=message /> })
                }}
                {move || {
                    match step.get() {
                        Step::Loading => view! { <Text>"Loading"</Text> }.into_any(),
                        Step::PickGym(list) => {
                            let items = list
                                .into_iter()
                                .map(|(id, name)| {
                                    let shown = name.clone();
                                    view! {
                                        <ListItem
                                            title=shown
                                            on_press=Callback::new(move |()| {
                                                gym.set(Some(id.clone()));
                                                gym_name.set(name.clone());
                                                step.set(first_step());
                                            })
                                        />
                                    }
                                })
                                .collect_view();
                            view! {
                                <Text>"Which gym are you in?"</Text>
                                <List>{items}</List>
                            }
                            .into_any()
                        }
                        Step::Input => view! {
                            <Text variant=TextVariant::Caption>{gym_name.get()}</Text>
                            {intent
                                .picks()
                                .then(|| {
                                    view! {
                                        <MenuGroup>
                                            <MenuRow
                                                title="Choose from my machines"
                                                on_press=Callback::new(move |()| {
                                                    error.set(None);
                                                    step.set(Step::Registered);
                                                })
                                            />
                                        </MenuGroup>
                                    }
                                })}
                            <Button
                                label="Scan QR code"
                                on_press=Callback::new(move |()| {
                                    error.set(None);
                                    camera_failed.set(false);
                                    step.set(Step::Scanning);
                                })
                            />
                            <Text>"Or type the number on the machine."</Text>
                            <TextField
                                label="Machine number"
                                value=number
                                on_input=Callback::new(move |v| number.set(v))
                                enterkeyhint="go"
                            />
                        }
                        .into_any(),
                        Step::Scanning => view! {
                            <ScanStep
                                on_code=Callback::new(move |text: String| {
                                    lookup.run(Scanned::Qr(text));
                                })
                                on_fail=Callback::new(move |()| {
                                    camera_failed.set(true);
                                    error.set(Some(
                                        "The camera is not available. Take a photo of the code instead."
                                            .to_string(),
                                    ));
                                    step.set(Step::Photo);
                                })
                                on_photo=Callback::new(move |()| {
                                    error.set(None);
                                    step.set(Step::Photo);
                                })
                                on_cancel=Callback::new(move |()| step.set(Step::Input))
                            />
                            {intent.picks().then(|| other_ways(step, error))}
                        }
                        .into_any(),
                        Step::Photo => view! {
                            <PhotoStep
                                on_code=Callback::new(move |text: String| {
                                    lookup.run(Scanned::Qr(text));
                                })
                                on_error=Callback::new(move |message: String| error.set(Some(message)))
                                on_cancel=Callback::new(move |()| {
                                    error.set(None);
                                    if camera_failed.get_untracked() {
                                        step.set(Step::Input);
                                    } else {
                                        step.set(Step::Scanning);
                                    }
                                })
                            />
                        }
                        .into_any(),
                        Step::Registered => view! {
                            <RegisteredStep
                                state=content_state.clone()
                                gym=gym.get_untracked().unwrap_or_else(|| RecordId::new(""))
                                intent=intent
                                error=error
                            />
                        }
                        .into_any(),
                        Step::Confirm(pending) => view! {
                            <ConfirmStep
                                state=content_state.clone()
                                pending=*pending
                                intent=intent
                                error=error
                                on_cancel=Callback::new(move |()| step.set(Step::Input))
                            />
                        }
                        .into_any(),
                        Step::Link(identifier) => view! {
                            <LinkStep
                                state=content_state.clone()
                                gym=gym.get_untracked().unwrap_or_else(|| RecordId::new(""))
                                identifier=Some(identifier)
                                intent=intent
                                error=error
                                wanted_name=wanted_name.clone()
                                pick_existing=link_pick
                                on_cancel=Callback::new(move |()| step.set(Step::Input))
                            />
                        }
                        .into_any(),
                        Step::Make => view! {
                            <LinkStep
                                state=content_state.clone()
                                gym=gym.get_untracked().unwrap_or_else(|| RecordId::new(""))
                                identifier=None
                                intent=intent
                                error=error
                                wanted_name=wanted_name.clone()
                                pick_existing=link_pick
                                on_cancel=Callback::new(move |()| back())
                            />
                        }
                        .into_any(),
                    }
                }}
            </Stack>
        </Page>
    }
}

/// Below the camera when a machine is being picked: the ways without it.
fn other_ways(step: RwSignal<Step>, error: RwSignal<Option<String>>) -> impl IntoView {
    let to = move |next: fn() -> Step| {
        Callback::new(move |()| {
            error.set(None);
            step.set(next());
        })
    };
    view! {
        <Button label="Type the number" variant=ButtonVariant::Tonal on_press=to(|| Step::Input) />
        <Button label="My machines" variant=ButtonVariant::Tonal on_press=to(|| Step::Registered) />
    }
}

/// The names of the exercises a machine is linked to.
async fn exercise_names(state: &AppState, machine: &Machine) -> Vec<String> {
    let all = state.exercises().list().await.unwrap_or_default();
    machine
        .exercises
        .iter()
        .filter_map(|id| all.iter().find(|e| &e.meta.id == id))
        .map(|e| e.name.clone())
        .collect()
}

/// The caption that names the QR reader in use. It fills in once the reader library has loaded or
/// failed (at most a few seconds).
fn reader_caption() -> impl Fn() -> String {
    let caption = RwSignal::new(String::new());
    leptos::task::spawn_local(async move {
        caption.try_set(engine().await.caption().to_owned());
    });
    move || caption.try_get().unwrap_or_default()
}

/// The live camera. Starts on show, stops when the step goes away.
#[component]
fn ScanStep(
    on_code: Callback<String>,
    on_fail: Callback<()>,
    on_photo: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let alive = StoredValue::new(true);
    let session: StoredValue<Option<Rc<ScanSession>>, LocalStorage> = StoredValue::new_local(None);
    on_cleanup(move || {
        alive.try_set_value(false);
        if let Some(Some(s)) = session.try_get_value() {
            s.stop();
        }
    });
    let started = StoredValue::new(false);
    let on_ready = Callback::new(move |video: web_sys::HtmlVideoElement| {
        if started.get_value() {
            return;
        }
        started.set_value(true);
        leptos::task::spawn_local(async move {
            let scan = match ScanSession::start(&video).await {
                Ok(s) => Rc::new(s),
                Err(_) => {
                    if alive.try_get_value() == Some(true) {
                        on_fail.run(());
                    }
                    return;
                }
            };
            if alive.try_get_value() != Some(true) {
                scan.stop();
                return;
            }
            session.set_value(Some(scan.clone()));
            let code = scan.next_code().await;
            scan.stop();
            if let Some(text) = code
                && alive.try_get_value() == Some(true)
            {
                on_code.run(text);
            }
        });
    });
    let reader = reader_caption();
    view! {
        <Text>"Point the camera at the QR code on the machine."</Text>
        <Text variant=TextVariant::Caption>{reader}</Text>
        <VideoView on_ready=on_ready />
        <Button label="Photo" on_press=on_photo />
        <Button label="Cancel" variant=ButtonVariant::Plain on_press=on_cancel />
    }
}

/// The registered machines of the active gym, then those of the other gyms grouped by gym name.
fn split_registered(
    machines: &[Machine],
    gyms: &[Gym],
    active: &RecordId,
) -> (Vec<MachineRow>, Vec<GymGroup>) {
    let (here, elsewhere): (Vec<Machine>, Vec<Machine>) =
        machines.iter().cloned().partition(|m| &m.gym == active);
    (
        sorted_machines(&here, gyms),
        group_by_gym(sorted_machines(&elsewhere, gyms)),
    )
}

/// The list of registered machines; a tap hands the machine back like a scanned one.
#[component]
fn RegisteredStep(
    state: AppState,
    gym: RecordId,
    intent: IdentifyIntent,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let lists: RwSignal<Option<(Vec<MachineRow>, Vec<GymGroup>)>> = RwSignal::new(None);
    leptos::task::spawn_local(async move {
        let machines = state.repository::<Machine>().list().await;
        let gyms = state.gyms().list().await;
        match (machines, gyms) {
            (Ok(m), Ok(g)) => lists.set(Some(split_registered(&m, &g, &gym))),
            _ => {
                error.set(Some("Could not read the machines.".to_string()));
                lists.set(Some((Vec::new(), Vec::new())));
            }
        }
    });
    let rows = move |rows: Vec<MachineRow>| {
        rows.into_iter()
            .map(|row| {
                let id = row.id;
                view! {
                    <MenuRow
                        title=row.name
                        value=row.summary
                        on_press=Callback::new(move |()| finish(intent, id.clone()))
                    />
                }
            })
            .collect_view()
    };
    move || match lists.get() {
        None => view! { <Text>"Loading"</Text> }.into_any(),
        Some((here, elsewhere)) => {
            let empty = here.is_empty() && elsewhere.is_empty();
            let here_view = (!here.is_empty()).then(|| {
                view! { <MenuGroup header="This gym">{rows(here)}</MenuGroup> }
            });
            let other_views = elsewhere
                .into_iter()
                .map(|group| {
                    let header = if group.gym.is_empty() {
                        "Other gyms".to_string()
                    } else {
                        group.gym
                    };
                    view! { <MenuGroup header=header>{rows(group.rows)}</MenuGroup> }
                })
                .collect_view();
            view! {
                {empty
                    .then(|| {
                        view! {
                            <Text variant=TextVariant::Caption>
                                "No machines yet. Go back to scan or type a code."
                            </Text>
                        }
                    })}
                {here_view} {other_views}
            }
            .into_any()
        }
    }
}

/// The photo path: a picture of the QR code, read in the page.
#[component]
fn PhotoStep(
    on_code: Callback<String>,
    on_error: Callback<String>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let on_file = Callback::new(move |file: web_sys::File| {
        leptos::task::spawn_local(async move {
            match decode_photo(&file).await {
                Ok(Some(text)) => on_code.run(text),
                Ok(None) => on_error.run(
                    "No QR code found in the photo. Try again or type the number.".to_string(),
                ),
                Err(e) => on_error.run(e.to_string()),
            }
        });
    });
    let reader = reader_caption();
    view! {
        <Text>"Take or choose a photo of the QR code."</Text>
        <Text variant=TextVariant::Caption>{reader}</Text>
        <FileInput label="Photo" accept="image/*" on_file=on_file />
        <Button label="Back" variant=ButtonVariant::Plain on_press=on_cancel />
    }
}

/// Shows a pre-filled machine; confirming saves it with the code linked.
#[component]
fn ConfirmStep(
    state: AppState,
    pending: Pending,
    intent: IdentifyIntent,
    error: RwSignal<Option<String>>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let machine = &pending.machine;
    let name = machine.name.clone();
    let exercises = if pending.exercise_names.is_empty() {
        "no exercise yet".to_string()
    } else {
        pending.exercise_names.join(", ")
    };
    let weights = describe_weights(machine);
    let codes = machine
        .identifiers
        .iter()
        .map(describe_identifier)
        .collect::<Vec<_>>()
        .join(", ");
    let save = Callback::new(move |()| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let state = state.clone();
        let pending = pending.clone();
        leptos::task::spawn_local(async move {
            match save_pending(&state, pending).await {
                Ok(id) => finish(intent, id),
                Err(message) => {
                    error.set(Some(message));
                    busy.set(false);
                }
            }
        });
    });
    view! {
        <Heading level=2>{name}</Heading>
        <Text>"Exercise: " {exercises}</Text>
        <Text>"Weights: " {weights}</Text>
        <Text variant=TextVariant::Caption>{codes}</Text>
        <Text>"Save this machine for this gym?"</Text>
        <Button label="Save machine" on_press=save disabled=busy />
        <Button label="Cancel" variant=ButtonVariant::Plain on_press=on_cancel />
    }
}

/// A code nobody knows: link it to a machine of this gym, or make a new machine.
#[component]
fn LinkStep(
    state: AppState,
    gym: RecordId,
    identifier: Option<Identifier>,
    intent: IdentifyIntent,
    error: RwSignal<Option<String>>,
    wanted_name: Option<String>,
    pick_existing: RwSignal<bool>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let machines: RwSignal<Vec<Machine>> = RwSignal::new(Vec::new());
    let loaded = RwSignal::new(false);
    let make_new = RwSignal::new(false);
    // The machine a tap on the list asks about, until the owner confirms or cancels.
    let asking: RwSignal<Option<Machine>> = RwSignal::new(None);
    let exercises: RwSignal<Vec<Exercise>> = RwSignal::new(Vec::new());
    let busy = RwSignal::new(false);
    let machine_name = RwSignal::new(wanted_name.unwrap_or_default());
    let maker = RwSignal::new(String::new());
    let measure = RwSignal::new(0usize);
    let model = RwSignal::new(String::new());
    let new_exercise = RwSignal::new(String::new());
    let picked_exercise: RwSignal<Option<usize>> = RwSignal::new(None);
    // What is wrong, shown at the field, or above the button for what no field is to blame for.
    let name_error = RwSignal::new(String::new());
    let exercise_error = RwSignal::new(String::new());
    let more = RwSignal::new(false);
    // The model chosen from the list, and the exercises it brought that are still wanted.
    let chosen_model: RwSignal<Option<&'static CatalogModel>> = RwSignal::new(None);
    let model_exercises: RwSignal<Vec<&'static str>> = RwSignal::new(Vec::new());
    let models_open = RwSignal::new(false);
    let model_query = RwSignal::new(String::new());
    // The name a model put into the name field; another model may replace it.
    let proposed = RwSignal::new(String::new());

    let load_state = state.clone();
    leptos::task::spawn_local(async move {
        machines.set(
            load_state
                .repository::<Machine>()
                .list()
                .await
                .unwrap_or_default(),
        );
        exercises.set(load_state.exercises().list().await.unwrap_or_default());
        loaded.set(true);
    });

    let gym_machines = {
        let gym = gym.clone();
        Signal::derive(move || {
            machines
                .get()
                .into_iter()
                .filter(|m| m.gym == gym)
                .collect::<Vec<_>>()
        })
    };

    let link_state = state.clone();
    let link_identifier_value = identifier.clone();
    let link_existing = Callback::new(move |machine: Machine| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let state = link_state.clone();
        let identifier = link_identifier_value.clone();
        let all = machines.get_untracked();
        leptos::task::spawn_local(async move {
            let Some(identifier) = identifier else {
                return;
            };
            let linked = match link_identifier(&machine, identifier, &all) {
                Ok(m) => m,
                Err(e) => {
                    error.set(Some(e.to_string()));
                    busy.set(false);
                    return;
                }
            };
            match state.repository::<Machine>().put(&linked).await {
                Ok(()) => finish(intent, linked.meta.id),
                Err(e) => {
                    error.set(Some(store_error(e)));
                    busy.set(false);
                }
            }
        });
    });

    let create_state = state.clone();
    let create_identifier = identifier.clone();
    let create_gym = gym.clone();
    // Shown once, next to "Create machine".
    let create_error = RwSignal::new(None::<String>);
    let create = Callback::new(move |()| {
        if busy.get_untracked() {
            return;
        }
        let (maker_text, model_text) = (maker.get_untracked(), model.get_untracked());
        error.set(None);
        create_error.set(None);
        name_error.set(String::new());
        exercise_error.set(String::new());
        let mut typed_name = machine_name.get_untracked().trim().to_string();
        let all = machines.get_untracked();
        if typed_name.is_empty()
            && let Some(chosen) = chosen_model.get_untracked()
        {
            typed_name = proposed_name(chosen, &create_gym, &all);
        }
        if typed_name.is_empty() {
            if maker_text.trim().is_empty() {
                name_error.set("Type a name, or the maker under More details.".to_string());
            }
        } else {
            let same_gym: Vec<Machine> = all
                .iter()
                .filter(|m| m.gym == create_gym)
                .cloned()
                .collect();
            if let Err(e) = validate_name(&typed_name, &same_gym, None) {
                name_error.set(format!("The name \"{typed_name}\" is not valid: {e}."));
            }
        }
        let typed = new_exercise.get_untracked();
        let picked = picked_exercise
            .get_untracked()
            .and_then(|i| exercises.get_untracked().get(i).map(|e| e.name.clone()));
        let found = Catalog::builtin()
            .models_of(&maker_text)
            .into_iter()
            .find(|m| m.name.eq_ignore_ascii_case(model_text.trim()));
        let typed = (!typed.trim().is_empty()).then_some(typed);
        // A chosen model brings its exercises; what is picked or typed is added. Without one,
        // the typed or picked exercise counts, else those of the model typed in full.
        let (mut starters, others) = if chosen_model.get_untracked().is_some() {
            (model_exercises.get_untracked(), [picked, typed])
        } else {
            (Vec::new(), [typed.or(picked), None])
        };
        let others: Vec<String> = others.into_iter().flatten().collect();
        if starters.is_empty() && others.is_empty() {
            match found {
                Some(m) if chosen_model.get_untracked().is_none() => {
                    starters = m.exercises.to_vec()
                }
                _ => {
                    exercise_error.set("Pick an exercise or type a new one.".to_string());
                    reveal_invalid();
                    return;
                }
            }
        }
        if !name_error.with_untracked(String::is_empty) {
            reveal_invalid();
            return;
        }
        let measure_idx = measure_at(measure.get_untracked());
        busy.set(true);
        error.set(None);
        let state = create_state.clone();
        let identifier = create_identifier.clone();
        let gym = create_gym.clone();
        let all = machines.get_untracked();
        leptos::task::spawn_local(async move {
            let result: Result<RecordId, String> = async {
                let mut linked = Vec::new();
                for name in starters {
                    add_once(&mut linked, ensure_starter(&state, name).await?);
                }
                for name in &others {
                    let id = ensure_exercise(&state, name, ExerciseKind::Machine, measure_idx);
                    add_once(&mut linked, id.await?);
                }
                let mut machine = new_from_name_plate(
                    &gym,
                    &maker_text,
                    &model_text,
                    &typed_name,
                    Catalog::builtin(),
                    &state.ids,
                    &state.clock,
                );
                machine.exercises = linked;
                let machine = match identifier {
                    Some(identifier) => {
                        link_identifier(&machine, identifier, &all).map_err(|e| e.to_string())?
                    }
                    None => machine,
                };
                state
                    .repository::<Machine>()
                    .put(&machine)
                    .await
                    .map_err(store_error)?;
                Ok(machine.meta.id)
            }
            .await;
            match result {
                Ok(id) => finish(intent, id),
                Err(message) => {
                    create_error.set(Some(message));
                    busy.set(false);
                }
            }
        });
    });

    let makers: Vec<String> = Catalog::builtin()
        .makers()
        .into_iter()
        .map(str::to_string)
        .collect();
    let maker_options = makers.clone();
    let maker_selected = Signal::derive(move || {
        let current = maker.get();
        makers
            .iter()
            .position(|m| m.eq_ignore_ascii_case(current.trim()))
    });
    let has_models = move || !Catalog::builtin().models_of(&maker.get()).is_empty();
    let forget_model = move || {
        chosen_model.set(None);
        model_exercises.set(Vec::new());
    };
    let set_maker = move |name: String| {
        if chosen_model
            .get_untracked()
            .is_some_and(|m| !m.maker.eq_ignore_ascii_case(name.trim()))
        {
            forget_model();
            model.set(String::new());
            if machine_name.get_untracked() == proposed.get_untracked() {
                machine_name.set(String::new());
            }
        }
        maker.set(name);
        name_error.set(String::new());
    };
    let name_gym = gym.clone();
    let choose_model = Callback::new(move |chosen: &'static CatalogModel| {
        let name = machines.with_untracked(|all| proposed_name(chosen, &name_gym, all));
        let current = machine_name.get_untracked();
        if current.trim().is_empty() || current == proposed.get_untracked() {
            proposed.set(name.clone());
            machine_name.set(name);
        }
        chosen_model.set(Some(chosen));
        model.set(chosen.name.to_string());
        model_exercises.set(chosen.exercises.to_vec());
        picked_exercise.set(None);
        name_error.set(String::new());
        exercise_error.set(String::new());
        models_open.set(false);
    });
    let model_list = move || {
        let found = Catalog::builtin().search_models(&maker.get(), &model_query.get());
        if found.is_empty() {
            return view! { <Text>"No model found. Close the list and type it yourself."</Text> }
                .into_any();
        }
        found
            .chunk_by(|a, b| a.line == b.line)
            .map(|group| {
                let rows = group
                    .iter()
                    .map(|&found| {
                        // The builtin catalog lives as long as the app.
                        let found: &'static CatalogModel = found;
                        view! {
                            <MenuRow
                                title=found.name
                                detail=found.exercises.join(", ")
                                chevron=false
                                on_press=Callback::new(move |()| choose_model.run(found))
                            />
                        }
                    })
                    .collect_view();
                view! { <MenuGroup header=group[0].line.to_string()>{rows}</MenuGroup> }
            })
            .collect_view()
            .into_any()
    };
    let open_models = Callback::new(move |()| {
        model_query.set(String::new());
        models_open.set(true);
    });
    let exercise_names = Signal::derive(move || {
        exercises
            .get()
            .into_iter()
            .map(|e| e.name)
            .collect::<Vec<_>>()
    });

    let existing_items = move || {
        gym_machines
            .get()
            .into_iter()
            .map(|machine| {
                let title = machine.name.clone();
                view! {
                    <ListItem
                        title=title
                        on_press=Callback::new(move |()| asking.set(Some(machine.clone())))
                    />
                }
            })
            .collect_view()
    };
    let link_actions = move || {
        vec![
            DialogAction::new(
                "Link",
                ButtonVariant::Primary,
                Callback::new(move |()| {
                    if let Some(machine) = asking.get_untracked() {
                        asking.set(None);
                        link_existing.run(machine);
                    }
                }),
            ),
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| asking.set(None)),
            ),
        ]
    };
    let has_machines = move || !gym_machines.get().is_empty();
    let without_code = identifier.is_none();
    let code_caption = identifier.as_ref().map(describe_identifier);
    let show_form = move || loaded.get() && (without_code || !has_machines() || make_new.get());
    let show_choices = move || loaded.get() && !without_code && has_machines() && !make_new.get();
    let details = move || {
        view! {
            <TextField
                label="Maker"
                value=maker
                on_input=Callback::new(set_maker)
            />
            <TextField
                label="Model (optional)"
                value=model
                on_input=Callback::new(move |v: String| {
                    if chosen_model.get_untracked().is_some_and(|m| m.name != v) {
                        forget_model();
                    }
                    model.set(v);
                })
            />
            <Text>"Measured by"</Text>
            <Choice
                options=Signal::derive(measure_options)
                selected=Signal::derive(move || Some(measure.get()))
                on_select=Callback::new(move |i: usize| measure.set(i))
            />
        }
    };
    let details = StoredValue::new_local(details);
    let form = move || {
        view! {
            <Heading level=2>"Make a new machine"</Heading>
            <Text>"Maker"</Text>
            <Choice
                options=maker_options.clone()
                selected=maker_selected
                on_select=Callback::new(move |i: usize| {
                    if let Some(m) = Catalog::builtin().makers().get(i) {
                        set_maker((*m).to_string());
                        open_models.run(());
                    }
                })
            />
            {move || match chosen_model.get() {
                Some(chosen) => {
                    view! {
                        <MenuGroup header="Model">
                            <MenuRow
                                title=chosen.name
                                value=Signal::stored("Change".to_string())
                                on_press=open_models
                            />
                        </MenuGroup>
                    }
                        .into_any()
                }
                None => {
                    has_models()
                        .then(|| {
                            view! {
                                <Button
                                    label="Choose a model"
                                    variant=ButtonVariant::Tonal
                                    on_press=open_models
                                />
                            }
                        })
                        .into_any()
                }
            }}
            <TextField
                label="Name"
                value=machine_name
                on_input=Callback::new(move |v| {
                    machine_name.set(v);
                    name_error.set(String::new());
                })
                error=name_error
            />
            {move || {
                let names = model_exercises.get();
                (!names.is_empty())
                    .then(|| {
                        let rows = names
                            .into_iter()
                            .map(|name| {
                                view! {
                                    <SplitMenuRow
                                        title=name
                                        icon=IconName::Dumbbell
                                        value=Signal::stored(String::new())
                                        on_press=Callback::new(|()| {})
                                        side_icon=IconName::Trash
                                        side_label=format!("Remove {name}")
                                        on_side=Callback::new(move |()| {
                                            model_exercises.update(|l| l.retain(|n| *n != name));
                                        })
                                    />
                                }
                            })
                            .collect_view();
                        view! { <MenuGroup header="Exercises of the model">{rows}</MenuGroup> }
                    })
            }}
            <Text>
                {move || {
                    if chosen_model.get().is_some() { "Add an exercise" } else { "Exercise" }
                }}
            </Text>
            <Choice
                options=exercise_names
                selected=picked_exercise
                on_select=Callback::new(move |i: usize| {
                    picked_exercise.update(|p| *p = (*p != Some(i)).then_some(i));
                    exercise_error.set(String::new());
                })
            />
            <TextField
                label="New exercise"
                value=new_exercise
                on_input=Callback::new(move |v| {
                    new_exercise.set(v);
                    exercise_error.set(String::new());
                })
                error=exercise_error
            />
            <Disclosure label="More details" open=more>
                {details.with_value(|d| d())}
            </Disclosure>
            {move || create_error.get().map(|message| view! { <Banner message=message /> })}
            <Button label="Create machine" on_press=create disabled=busy />
        }
    };

    view! {
        {code_caption
            .map(|caption| {
                view! {
                    <Text>"This code is new here."</Text>
                    <Text variant=TextVariant::Caption>{caption}</Text>
                }
            })}
        <Show when=move || show_choices() && !pick_existing.get()>
            <Button
                label="Link to an existing machine"
                on_press=Callback::new(move |()| pick_existing.set(true))
            />
            <Button
                label="Make a new machine"
                on_press=Callback::new(move |()| make_new.set(true))
            />
        </Show>
        <Show when=move || has_machines() && pick_existing.get()>
            <Heading level=2>"Which machine is this code for?"</Heading>
            <List>{existing_items}</List>
        </Show>
        <Show when=move || show_form() && !pick_existing.get()>{form()}</Show>
        <Show when=move || !pick_existing.get()>
            <Button label="Cancel" variant=ButtonVariant::Plain on_press=on_cancel />
        </Show>
        <Show when=move || models_open.get()>
            <Sheet title="Models" on_close=Callback::new(move |()| models_open.set(false))>
                <Stack>
                    <TextField
                        label="Search models"
                        value=model_query
                        on_input=Callback::new(move |v| model_query.set(v))
                        enterkeyhint="search"
                    />
                    {model_list}
                </Stack>
            </Sheet>
        </Show>
        <Show when=move || asking.with(Option::is_some)>
            <Dialog title="Link this code to the machine?" actions=link_actions()>
                <Text>
                    {move || asking.get().map(|m| m.name).unwrap_or_default()}
                </Text>
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::Timestamp;

    fn gym(id: &str, name: &str) -> Gym {
        Gym {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
            position: None,
            aliases: Vec::new(),
        }
    }

    #[test]
    fn the_only_gym_is_chosen() {
        let gyms = vec![gym("a", "Alpha")];
        assert_eq!(
            choose_active_gym(None, None, &gyms),
            GymChoice::Chosen(RecordId::new("a"))
        );
    }

    #[test]
    fn the_running_workouts_gym_wins() {
        let gyms = vec![gym("a", "Alpha"), gym("b", "Beta")];
        assert_eq!(
            choose_active_gym(None, Some(&RecordId::new("b")), &gyms),
            GymChoice::Chosen(RecordId::new("b"))
        );
    }

    #[test]
    fn the_single_gym_setting_never_asks() {
        let gyms = vec![gym("a", "Alpha"), gym("b", "Beta")];
        assert_eq!(
            choose_active_gym(Some(&RecordId::new("b")), None, &gyms),
            GymChoice::Chosen(RecordId::new("b"))
        );
        // A single gym that is gone falls back to the normal choice.
        assert!(matches!(
            choose_active_gym(Some(&RecordId::new("x")), None, &gyms),
            GymChoice::Ask(_)
        ));
    }

    #[test]
    fn several_gyms_without_a_workout_ask() {
        let gyms = vec![gym("b", "Beta"), gym("a", "Alpha")];
        assert_eq!(
            choose_active_gym(None, None, &gyms),
            GymChoice::Ask(vec![
                (RecordId::new("a"), "Alpha".to_string()),
                (RecordId::new("b"), "Beta".to_string()),
            ])
        );
    }

    #[test]
    fn a_deleted_workout_gym_is_ignored() {
        let mut gone = gym("x", "Gone");
        gone.meta.soft_delete(Timestamp(2));
        let gyms = vec![gone, gym("a", "Alpha")];
        assert_eq!(
            choose_active_gym(None, Some(&RecordId::new("x")), &gyms),
            GymChoice::Chosen(RecordId::new("a"))
        );
    }

    #[test]
    fn no_gym_means_none() {
        assert_eq!(choose_active_gym(None, None, &[]), GymChoice::None);
    }

    #[test]
    fn identifiers_are_described() {
        assert_eq!(
            describe_identifier(&Identifier::Number("12".into())),
            "Machine number: 12"
        );
        assert_eq!(
            describe_identifier(&Identifier::QrText("X1".into())),
            "QR text: X1"
        );
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;
    use pumpen_core::kinds::MachineType;
    use pumpen_core::record::{RecordMeta, Timestamp};
    use pumpen_core::units::Grams;
    use pumpen_core::weights::generate_kg;

    fn gym(id: &str, name: &str) -> Gym {
        Gym {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
            position: None,
            aliases: Vec::new(),
        }
    }

    fn machine(id: &str, gym: &str, name: &str) -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new(gym),
            name: name.to_string(),
            maker: None,
            model: None,
            machine_type: MachineType::Other,
            exercises: Vec::new(),
            identifiers: Vec::new(),
            weights: generate_kg(Grams::new(5000), Grams::new(5000), 2).unwrap(),
            setting_fields: Vec::new(),
            per_exercise_only: false,
            aliases: Vec::new(),
        }
    }

    #[test]
    fn registered_machines_split_into_this_gym_and_the_others() {
        let gyms = vec![gym("g1", "Home"), gym("g2", "Club")];
        let machines = vec![
            machine("m1", "g1", "Row"),
            machine("m2", "g2", "Press"),
            machine("m3", "g1", "Abs"),
        ];
        let (here, others) = split_registered(&machines, &gyms, &RecordId::new("g1"));
        let here: Vec<_> = here.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(here, vec!["Abs", "Row"]);
        assert_eq!(others.len(), 1);
        assert_eq!(others[0].gym, "Club");
        assert_eq!(others[0].rows[0].name, "Press");
    }

    #[test]
    fn the_next_name_is_taken_once() {
        set_next_machine_name(Some("  Rower ".to_string()));
        assert_eq!(take_next_machine_name(), Some("Rower".to_string()));
        assert_eq!(take_next_machine_name(), None);
        set_next_machine_name(Some("   ".to_string()));
        assert_eq!(take_next_machine_name(), None);
    }

    #[test]
    fn a_valid_wanted_name_replaces_the_generated_one() {
        let gym = RecordId::new("g");
        let (name, problem) = name_for_new_machine(Some("Rower"), "Gym80 Press", &gym, &[]);
        assert_eq!((name.as_str(), problem), ("Rower", None));
    }

    #[test]
    fn no_wanted_name_keeps_the_generated_one() {
        let gym = RecordId::new("g");
        let (name, problem) = name_for_new_machine(None, "Gym80 Press", &gym, &[]);
        assert_eq!((name.as_str(), problem), ("Gym80 Press", None));
    }

    #[test]
    fn a_name_taken_in_the_gym_falls_back_with_a_reason() {
        let gym = RecordId::new("g");
        let others = vec![machine("m", "g", "rower"), machine("n", "h", "Other")];
        let (name, problem) = name_for_new_machine(Some("Rower"), "Gym80 Press", &gym, &others);
        assert_eq!(name, "Gym80 Press");
        assert!(problem.is_some());
        let (name, problem) = name_for_new_machine(Some("Other"), "Gym80 Press", &gym, &others);
        assert_eq!((name.as_str(), problem), ("Other", None));
    }
}
