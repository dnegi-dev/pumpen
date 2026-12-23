//! Screen `gym` (the hub of one gym). Task #175.
//!
//! Rows Name, Location, Machines and Plans here, and a red row that removes the gym (hidden for
//! the last gym). Name and Location edit in a `Dialog`; Machines opens the machine list of this
//! gym; Plans here lists each plan with "fits" or how many exercises are not here.

use leptos::prelude::*;
use pumpen_core::adapt::{Fit, fit_plan};
use pumpen_core::exercise::Exercise;
use pumpen_core::geocode::{GeocodeError, may_request};
use pumpen_core::gym::{self, GeoPoint, Gym, confirm_position};
use pumpen_core::machine::Machine;
use pumpen_core::person::validate_name;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::RecordId;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow, RowTone};
use pumpen_ui::text::{Button, ButtonVariant, Heading, PageTitle, Text, TextVariant};

use super::gyms::{FIX_TIMEOUT_MS, machines_text};
use super::identify::set_next_gym;
use crate::nav::{Nav, Screen, back, navigate, show_toast};
use crate::platform::{geo, geocode};
use crate::state::AppState;

/// How many steps of a plan have an exercise that is not here.
pub(crate) fn missing_count(fits: &[Fit]) -> usize {
    fits.iter()
        .filter(|f| matches!(f, Fit::Missing { .. }))
        .count()
}

/// "3 of 4 plans fit", "No plans yet".
pub(crate) fn fit_summary(fitting: usize, total: usize) -> String {
    match total {
        0 => "No plans yet".to_string(),
        1 => format!("{fitting} of 1 plan fits"),
        n => format!("{fitting} of {n} plans fit"),
    }
}

/// "Fits" or "2 not here" for a plan with `missing` steps whose exercise is not here.
pub(crate) fn plan_fit_text(missing: usize) -> String {
    if missing == 0 {
        "Fits".to_string()
    } else {
        format!("{missing} not here")
    }
}

/// The text of the remove dialog: names the machines that go with the gym.
pub(crate) fn remove_text(name: &str, machines: usize) -> String {
    match machines {
        0 => format!("Removes {name}. Past workouts stay."),
        1 => format!("Removes {name} and its 1 machine. Past workouts stay."),
        n => format!("Removes {name} and its {n} machines. Past workouts stay."),
    }
}

/// The live plans with how many of their steps are not at `gym`, by plan name. `Unknown` counts
/// as fitting.
pub(crate) fn plan_fits(
    plans: &[Plan],
    gym: &RecordId,
    exercises: &[Exercise],
    machines: &[Machine],
) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = plans
        .iter()
        .filter(|p| !p.meta.is_deleted())
        .map(|p| {
            (
                p.name.clone(),
                missing_count(&fit_plan(p, gym, exercises, machines)),
            )
        })
        .collect();
    list.sort_by_key(|(name, _)| name.to_lowercase());
    list
}

fn gym_id() -> Option<RecordId> {
    use_context::<Nav>().and_then(|nav| match nav.screen().get_untracked() {
        Screen::Gym(id) => Some(id),
        _ => None,
    })
}

/// Why the address search did not give a position.
fn search_failed_text(error: &GeocodeError) -> String {
    match error {
        GeocodeError::Offline => "No connection. Try again later.".to_string(),
        GeocodeError::Timeout => "The search took too long. Try again later.".to_string(),
        other => format!("The address search failed: {other}."),
    }
}

/// The hub of one gym.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    set_next_gym(None);
    let id = gym_id().unwrap_or_else(|| RecordId::new(""));
    let current: RwSignal<Option<Gym>> = RwSignal::new(None);
    let gyms: RwSignal<Vec<Gym>> = RwSignal::new(Vec::new());
    let machines: RwSignal<Vec<Machine>> = RwSignal::new(Vec::new());
    let plans: RwSignal<Vec<Plan>> = RwSignal::new(Vec::new());
    let exercises: RwSignal<Vec<Exercise>> = RwSignal::new(Vec::new());
    let loaded = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let renaming = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(String::new());
    let locating = RwSignal::new(false);
    let locating_busy = RwSignal::new(false);
    let address = RwSignal::new(String::new());
    let found_text = RwSignal::new(None::<String>);
    // Start of the last address request in ms, for the one-per-second limit.
    let last_lookup = RwSignal::new(None::<u64>);
    let fits_open = RwSignal::new(false);
    let removing = RwSignal::new(false);
    {
        let state = state.clone();
        let id = id.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let list = state.gyms().list().await.unwrap_or_default();
            current.try_set(list.iter().find(|g| g.meta.id == id).cloned());
            gyms.try_set(list);
            machines.try_set(
                state
                    .repository::<Machine>()
                    .list()
                    .await
                    .unwrap_or_default(),
            );
            plans.try_set(state.repository::<Plan>().list().await.unwrap_or_default());
            exercises.try_set(state.exercises().list().await.unwrap_or_default());
            loaded.try_set(true);
        });
    }
    let save = {
        let state = state.clone();
        Callback::new(move |(changed, notice): (Gym, &'static str)| {
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let mut changed = changed;
                changed.meta.touch(state.clock.now());
                match state.gyms().put(&changed).await {
                    Ok(()) => {
                        gyms.update(|list| {
                            if let Some(slot) =
                                list.iter_mut().find(|g| g.meta.id == changed.meta.id)
                            {
                                *slot = changed.clone();
                            }
                        });
                        current.try_set(Some(changed));
                        error.try_set(None);
                        show_toast(notice);
                    }
                    Err(e) => {
                        error.try_set(Some(format!("Could not save: {e}")));
                    }
                }
            });
        })
    };
    let open_rename = Callback::new(move |()| {
        if let Some(g) = current.get_untracked() {
            name.set(g.name);
            name_error.set(String::new());
            renaming.set(true);
        }
    });
    let rename = Callback::new(move |()| {
        let Some(mut g) = current.get_untracked() else {
            return;
        };
        match validate_name(
            &name.get_untracked(),
            &gyms.get_untracked(),
            Some(&g.meta.id),
        ) {
            Ok(valid) => g.name = valid,
            Err(e) => {
                name_error.set(e.to_string());
                return;
            }
        }
        renaming.set(false);
        save.run((g, "Saved"));
    });
    let use_position = Callback::new(move |()| {
        if locating_busy.get_untracked() {
            return;
        }
        let Some(g) = current.get_untracked() else {
            return;
        };
        locating_busy.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            match geo::current_position(FIX_TIMEOUT_MS).await {
                Ok(p) => {
                    let mut g = g;
                    let now = state_now();
                    confirm_position(
                        &mut g,
                        GeoPoint {
                            lat: p.lat,
                            lon: p.lon,
                        },
                        now,
                    );
                    locating.try_set(false);
                    save.run((g, "Location saved"));
                }
                Err(_) => {
                    locating.try_set(false);
                    show_toast("The position is not available");
                }
            }
            locating_busy.try_set(false);
        });
    });
    let clock = state.clock;
    // One address search per tap, at most one per second. Nothing is sent while typing.
    let find_position = Callback::new(move |()| {
        let typed = address.get_untracked().trim().to_string();
        if typed.is_empty() {
            found_text.set(Some("Type an address first.".to_string()));
            return;
        }
        let now = js_sys::Date::now() as u64;
        if !may_request(last_lookup.get_untracked(), now) {
            return;
        }
        let Some(mut g) = current.get_untracked() else {
            return;
        };
        last_lookup.set(Some(now));
        found_text.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match geocode::find_position(&typed).await {
                Ok(Some(point)) => {
                    confirm_position(&mut g, point, clock.now());
                    locating.try_set(false);
                    save.run((g, "Location saved"));
                }
                Ok(None) => {
                    found_text.try_set(Some("Nothing found, try a more exact address".to_string()));
                }
                Err(e) => {
                    found_text.try_set(Some(search_failed_text(&e)));
                }
            }
        });
    });
    let clear_position = Callback::new(move |()| {
        if let Some(mut g) = current.get_untracked() {
            g.position = None;
            locating.set(false);
            save.run((g, "Location cleared"));
        }
    });
    let remove = {
        let state = state.clone();
        Callback::new(move |()| {
            removing.set(false);
            let Some(mut g) = current.get_untracked() else {
                return;
            };
            let now = state.clock.now();
            let mut all = machines.get_untracked();
            let removed = match gym::remove(&mut g, &gyms.get_untracked(), &mut all, now) {
                Ok(indices) => indices,
                Err(e) => {
                    error.set(Some(e.to_string()));
                    return;
                }
            };
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                for i in removed {
                    if let Err(e) = state.repository::<Machine>().put(&all[i]).await {
                        error.try_set(Some(format!("Could not save: {e}")));
                        return;
                    }
                }
                match state.gyms().put(&g).await {
                    Ok(()) => {
                        show_toast("Gym removed");
                        back();
                    }
                    Err(e) => {
                        error.try_set(Some(format!("Could not save: {e}")));
                    }
                }
            });
        })
    };
    let machine_count = {
        let id = id.clone();
        Memo::new(move |_| {
            machines
                .get()
                .iter()
                .filter(|m| !m.meta.is_deleted() && m.gym == id)
                .count()
        })
    };
    let fits = {
        let id = id.clone();
        Memo::new(move |_| plan_fits(&plans.get(), &id, &exercises.get(), &machines.get()))
    };
    let can_remove = Memo::new(move |_| {
        current
            .get()
            .is_some_and(|g| gym::can_remove(&g, &gyms.get()))
    });
    let location = Signal::derive(move || {
        match current.get().and_then(|g| g.position) {
            Some(_) => "Set",
            None => "Not set",
        }
        .to_string()
    });
    let machines_value = Signal::derive(move || machines_text(machine_count.get()));
    let fits_value = Signal::derive(move || {
        let list = fits.get();
        fit_summary(list.iter().filter(|(_, m)| *m == 0).count(), list.len())
    });
    let machines_id = id.clone();
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                {
                    let machines_id = machines_id.clone();
                    move || {
                        let machines_id = machines_id.clone();
                        match (current.get().is_some(), loaded.get()) {
                            (true, _) => view! {
                                <PageTitle
                                    title=current.get().map(|g| g.name).unwrap_or_default()
                                    overline="Gym"
                                />
                                <MenuGroup>
                                    <MenuRow
                                        title="Name"
                                        icon=IconName::Pencil
                                        value=Signal::derive(move || {
                                            current.get().map(|g| g.name).unwrap_or_default()
                                        })
                                        on_press=open_rename
                                    />
                                    <MenuRow
                                        title="Location"
                                        icon=IconName::Pin
                                        value=location
                                        on_press=Callback::new(move |()| locating.set(true))
                                    />
                                    <MenuRow
                                        title="Machines"
                                        icon=IconName::Scan
                                        value=machines_value
                                        on_press=Callback::new(move |()| {
                                            navigate(Screen::Machines(Some(machines_id.clone())))
                                        })
                                    />
                                    <Show when=move || !fits.get().is_empty()>
                                        <MenuRow
                                            title="Plans here"
                                            icon=IconName::List
                                            value=fits_value
                                            on_press=Callback::new(move |()| fits_open.set(true))
                                        />
                                    </Show>
                                </MenuGroup>
                                <Show when=move || can_remove.get()>
                                    <MenuGroup>
                                        <MenuRow
                                            title="Remove gym"
                                            icon=IconName::Trash
                                            tone=RowTone::Danger
                                            on_press=Callback::new(move |()| removing.set(true))
                                        />
                                    </MenuGroup>
                                </Show>
                            }
                            .into_any(),
                            (false, true) => view! {
                                <Heading level=1>"Gym not found"</Heading>
                                <Text variant=TextVariant::Caption>
                                    "This gym is not on this phone."
                                </Text>
                            }
                            .into_any(),
                            (false, false) => view! { <Text>"Loading"</Text> }.into_any(),
                        }
                    }
                }
            </Stack>
        </Page>
        <Show when=move || renaming.get()>
            <Dialog
                title="Name"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| renaming.set(false)),
                    ),
                    DialogAction::new("Save", ButtonVariant::Primary, rename),
                ]
            >
                <TextField
                    label="Gym name"
                    value=name
                    on_input=Callback::new(move |v: String| {
                        name_error.set(String::new());
                        name.set(v);
                    })
                    error=name_error
                />
            </Dialog>
        </Show>
        <Show when=move || locating.get()>
            <Dialog
                title="Location"
                actions={
                    let mut actions = vec![
                        DialogAction::new(
                            "Cancel",
                            ButtonVariant::Plain,
                            Callback::new(move |()| locating.set(false)),
                        ),
                    ];
                    if current.get_untracked().is_some_and(|g| g.position.is_some()) {
                        actions.push(DialogAction::new("Clear", ButtonVariant::Danger, clear_position));
                    }
                    actions
                        .push(
                            DialogAction::new("Use my position", ButtonVariant::Primary, use_position)
                                .disabled(Signal::derive(move || locating_busy.get())),
                        );
                    actions
                }
            >
                <Stack gap=Gap::Small>
                    <Text>
                        "pumpen picks this gym when you start a workout nearby. The position stays on this phone."
                    </Text>
                    <TextField
                        label="Address or place"
                        value=address
                        on_input=Callback::new(move |v: String| {
                            found_text.set(None);
                            address.set(v);
                        })
                        inputmode="search"
                        enterkeyhint="search"
                    />
                    <Button label="Find position" variant=ButtonVariant::Tonal on_press=find_position />
                    <Text variant=TextVariant::Caption>"Sends this address to OpenStreetMap."</Text>
                    <Button
                        label="Privacy notice"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(|()| navigate(Screen::Privacy))
                    />
                    {move || found_text.get().map(|text| view! { <Text>{text}</Text> })}
                </Stack>
            </Dialog>
        </Show>
        <Show when=move || fits_open.get()>
            <Dialog
                title="Plans here"
                actions=vec![
                    DialogAction::new(
                        "Close",
                        ButtonVariant::Primary,
                        Callback::new(move |()| fits_open.set(false)),
                    ),
                ]
            >
                <Text variant=TextVariant::Caption>
                    "Exercises that are on no machine yet count as fitting."
                </Text>
                <MenuGroup>
                    {move || {
                        fits.get()
                            .into_iter()
                            .map(|(plan, missing)| {
                                view! {
                                    <MenuRow
                                        title=plan
                                        chevron=false
                                        value=Signal::stored(plan_fit_text(missing))
                                        on_press=Callback::new(|()| {})
                                    />
                                }
                            })
                            .collect_view()
                    }}
                </MenuGroup>
            </Dialog>
        </Show>
        <Show when=move || removing.get()>
            <Dialog
                title="Remove this gym?"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| removing.set(false)),
                    ),
                    DialogAction::new("Remove", ButtonVariant::Danger, remove),
                ]
            >
                <Text>
                    {move || {
                        remove_text(
                            &current.get().map(|g| g.name).unwrap_or_default(),
                            machine_count.get(),
                        )
                    }}
                </Text>
            </Dialog>
        </Show>
    }
}

fn state_now() -> pumpen_core::record::Timestamp {
    use_context::<AppState>()
        .map(|s| s.clock.now())
        .unwrap_or(pumpen_core::record::Timestamp(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::adapt::Proposal;
    use pumpen_core::kinds::{ExerciseKind, MachineType, Measure};
    use pumpen_core::plan::PlanStep;
    use pumpen_core::record::{RecordMeta, Timestamp};
    use pumpen_core::units::Grams;
    use pumpen_core::weights::generate_kg;

    fn exercise(id: &str) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: id.to_string(),
            kind: ExerciseKind::Machine,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: vec![],
            workout_types: vec![],
        }
    }

    fn machine(id: &str, gym: &str, exercises: &[&str]) -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new(gym),
            name: id.to_string(),
            maker: None,
            model: None,
            machine_type: MachineType::Other,
            exercises: exercises.iter().map(|e| RecordId::new(*e)).collect(),
            identifiers: Vec::new(),
            weights: generate_kg(Grams::new(5000), Grams::new(5000), 2).unwrap(),
            setting_fields: Vec::new(),
            per_exercise_only: false,
            aliases: Vec::new(),
        }
    }

    fn plan(name: &str, exercises: &[&str]) -> Plan {
        Plan {
            meta: RecordMeta::new(RecordId::new(name), Timestamp(1)),
            name: name.to_string(),
            steps: exercises
                .iter()
                .map(|e| PlanStep {
                    exercise: RecordId::new(*e),
                    machine: None,
                    target_sets: 3,
                    target_reps: 8,
                    target_weight: None,
                    target_seconds: None,
                })
                .collect(),
            workout_type: None,
        }
    }

    #[test]
    fn plans_fit_when_ready_or_unknown_and_count_missing_steps() {
        let exercises = vec![exercise("bench"), exercise("press"), exercise("yoga")];
        // Gym b has a press, no bench; bench is on a machine in gym a. Yoga is on no machine.
        let machines = vec![
            machine("m1", "a", &["bench"]),
            machine("m2", "b", &["press"]),
        ];
        let plans = vec![
            plan("Both", &["bench", "press"]),
            plan("Press", &["press"]),
            plan("Yoga", &["yoga"]),
        ];
        let at_b = plan_fits(&plans, &RecordId::new("b"), &exercises, &machines);
        assert_eq!(
            at_b,
            vec![
                ("Both".to_string(), 1),
                ("Press".to_string(), 0),
                ("Yoga".to_string(), 0)
            ]
        );
        // A gym without machines never warns.
        let at_c = plan_fits(&plans, &RecordId::new("c"), &exercises, &machines);
        assert!(at_c.iter().all(|(_, missing)| *missing == 0));
    }

    #[test]
    fn missing_steps_are_counted_with_or_without_proposals() {
        let fits = vec![
            Fit::Unknown,
            Fit::Missing { proposals: vec![] },
            Fit::Missing {
                proposals: Vec::<Proposal>::new(),
            },
        ];
        assert_eq!(missing_count(&fits), 2);
    }

    #[test]
    fn texts_read_in_plain_words() {
        assert_eq!(fit_summary(3, 4), "3 of 4 plans fit");
        assert_eq!(fit_summary(1, 1), "1 of 1 plan fits");
        assert_eq!(fit_summary(0, 0), "No plans yet");
        assert_eq!(plan_fit_text(0), "Fits");
        assert_eq!(plan_fit_text(2), "2 not here");
        assert_eq!(
            remove_text("Gym B", 14),
            "Removes Gym B and its 14 machines. Past workouts stay."
        );
        assert_eq!(
            remove_text("Gym B", 0),
            "Removes Gym B. Past workouts stay."
        );
    }
}
