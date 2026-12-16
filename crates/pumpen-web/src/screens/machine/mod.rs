//! Screen `machine`. Owned by task #41, split into a hub and sub-pages by task #143.
//!
//! The hub shows one row per sub-page (Details, Exercises, Weights, Settings, Codes) with a
//! summary, and a red row that removes the machine. Each sub-page has one job. All rules are in
//! `pumpen-core`; the screens combine `pumpen-ui` components, show errors and save through the
//! repository.

mod codes;
mod details;
mod exercises;
mod fields;
mod weights;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::kinds::Measure;
use pumpen_core::machine::{Identifier, Machine};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::RecordId;
use pumpen_core::weights::format_kg;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow, RowTone};
use pumpen_ui::text::{ButtonVariant, Heading, PageTitle, Text, TextVariant};

use crate::nav::{MachinePart, Nav, Screen, back, navigate, show_toast, use_bar};
use crate::state::AppState;

/// The ways a set can be measured, in the order the choice shows them.
const MEASURES: [(Measure, &str); 3] = [
    (Measure::Weight, "Weight"),
    (Measure::Level, "Level"),
    (Measure::Duration, "Time only"),
];

/// The labels of the measure choice.
pub(crate) fn measure_options() -> Vec<String> {
    MEASURES.iter().map(|(_, l)| (*l).to_string()).collect()
}

/// The position of `measure` in the measure choice.
pub(crate) fn measure_index(measure: Measure) -> usize {
    MEASURES
        .iter()
        .position(|(m, _)| *m == measure)
        .unwrap_or(0)
}

/// The measure at `index` of the measure choice; out of range falls back to weight.
pub(crate) fn measure_at(index: usize) -> Measure {
    MEASURES.get(index).map_or(Measure::Weight, |(m, _)| *m)
}

/// The handles every page of the machine shares. All of them are `Copy`.
#[derive(Clone, Copy)]
pub(super) struct Ctx {
    pub state: StoredValue<AppState, LocalStorage>,
    pub machine: RwSignal<Option<Machine>>,
    pub exercises: RwSignal<Vec<Exercise>>,
    pub error: RwSignal<Option<String>>,
    pub loaded: RwSignal<bool>,
}

impl Ctx {
    /// Loads the machine `id` and the exercises in the background.
    fn load(id: Option<RecordId>) -> Ctx {
        let state = use_context::<AppState>().expect("the shell provides AppState");
        let ctx = Ctx {
            state: StoredValue::new_local(state),
            machine: RwSignal::new(None),
            exercises: RwSignal::new(Vec::new()),
            error: RwSignal::new(None),
            loaded: RwSignal::new(false),
        };
        wasm_bindgen_futures::spawn_local(async move {
            let state = ctx.state.get_value();
            if let Some(id) = id {
                match state.repository::<Machine>().get(&id).await {
                    Ok(machine) => ctx.machine.set(machine.filter(|m| !m.meta.is_deleted())),
                    Err(e) => ctx.error.set(Some(e.to_string())),
                }
            }
            match state.exercises().list().await {
                Ok(list) => ctx.exercises.set(list),
                Err(e) => ctx.error.set(Some(e.to_string())),
            }
            ctx.loaded.set(true);
        });
        ctx
    }

    /// Changes a copy of the machine and saves it. `change` returns the error to show instead
    /// of saving; `done` runs after a successful save. A saved change shows `notice` as a toast.
    pub fn apply(
        self,
        notice: &str,
        change: impl FnOnce(&mut Machine, &AppState) -> Result<(), String>,
        done: impl FnOnce() + 'static,
    ) {
        let Some(mut machine) = self.machine.get_untracked() else {
            return;
        };
        let state = self.state.get_value();
        self.error.set(None);
        if let Err(message) = change(&mut machine, &state) {
            self.error.set(Some(message));
            return;
        }
        machine.meta.touch(state.clock.now());
        let notice = notice.to_string();
        wasm_bindgen_futures::spawn_local(async move {
            match state.repository::<Machine>().put(&machine).await {
                Ok(()) => {
                    self.machine.set(Some(machine));
                    show_toast(notice);
                    done();
                }
                Err(e) => self.error.set(Some(e.to_string())),
            }
        });
    }

    pub fn fail(self, message: String) {
        self.error.set(Some(message));
    }
}

/// The screen id of the machine this screen shows.
fn machine_id() -> Option<RecordId> {
    use_context::<Nav>().and_then(|nav| match nav.screen().get_untracked() {
        Screen::Machine(id) | Screen::MachinePart(id, _) => Some(id),
        _ => None,
    })
}

/// The tap bar of a sub-page with a form: Back (asks first while `dirty`) and Next "Save".
/// Returns the signal that opens the "Discard changes?" dialog; show it with `DiscardDialog`.
pub(super) fn use_save_bar(dirty: Signal<bool>, on_save: Callback<()>) -> RwSignal<bool> {
    let asking = RwSignal::new(false);
    use_bar(
        Signal::derive(move || {
            Some(BarAction::new(
                "Back",
                Callback::new(move |()| {
                    if dirty.get_untracked() {
                        asking.set(true);
                    } else {
                        back();
                    }
                }),
            ))
        }),
        Signal::derive(move || Some(BarAction::new("Save", on_save))),
    );
    asking
}

/// Asks whether to throw away the edits of a sub-page when `asking` is set.
#[component]
pub(super) fn DiscardDialog(asking: RwSignal<bool>) -> impl IntoView {
    view! {
        <Show when=move || asking.get()>
            <Dialog
                title="Discard changes?"
                actions=vec![
                    DialogAction::new(
                        "Keep editing",
                        ButtonVariant::Plain,
                        Callback::new(move |()| asking.set(false)),
                    ),
                    DialogAction::new(
                        "Discard",
                        ButtonVariant::Danger,
                        Callback::new(move |()| {
                            asking.set(false);
                            back();
                        }),
                    ),
                ]
            >
                <Text>"The edits on this page are not saved."</Text>
            </Dialog>
        </Show>
    }
}

/// The "not found" and loading states around a loaded machine's page.
fn not_found() -> impl IntoView {
    view! {
        <Heading level=1>"Machine not found"</Heading>
        <Text variant=TextVariant::Caption>"This machine is not on this phone."</Text>
    }
}

/// The machine hub: a row per sub-page.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let ctx = Ctx::load(machine_id());
    let present = Memo::new(move |_| ctx.machine.get().is_some());
    view! {
        <Page scroll=true>
            <Stack>
                {move || ctx.error.get().map(|message| view! { <Banner message=message /> })}
                {move || match (present.get(), ctx.loaded.get()) {
                    (true, _) => view! { <Hub ctx=ctx /> }.into_any(),
                    (false, true) => not_found().into_any(),
                    (false, false) => view! { <Text>"Loading"</Text> }.into_any(),
                }}
            </Stack>
        </Page>
    }
}

/// One sub-page of a machine, chosen by the current screen.
#[allow(non_snake_case)]
pub fn Part() -> impl IntoView {
    let part = use_context::<Nav>()
        .and_then(|nav| match nav.screen().get_untracked() {
            Screen::MachinePart(_, part) => Some(part),
            _ => None,
        })
        .unwrap_or(MachinePart::Details);
    let ctx = Ctx::load(machine_id());
    let present = Memo::new(move |_| ctx.machine.get().is_some());
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                {move || ctx.error.get().map(|message| view! { <Banner message=message /> })}
                {move || match (present.get(), ctx.loaded.get()) {
                    (true, _) => {
                        let overline = ctx
                            .machine
                            .get_untracked()
                            .map(|m| m.name)
                            .unwrap_or_default();
                        let body = match part {
                            MachinePart::Details => view! { <details::Details ctx=ctx /> }.into_any(),
                            MachinePart::Exercises => {
                                view! { <exercises::Exercises ctx=ctx /> }.into_any()
                            }
                            MachinePart::Weights => {
                                view! { <weights::Weights ctx=ctx /> }.into_any()
                            }
                            MachinePart::Fields => view! { <fields::Fields ctx=ctx /> }.into_any(),
                            MachinePart::Codes => view! { <codes::Codes ctx=ctx /> }.into_any(),
                        };
                        view! {
                            <PageTitle title=part_title(part) overline=overline />
                            {body}
                        }
                        .into_any()
                    }
                    (false, true) => not_found().into_any(),
                    (false, false) => view! { <Text>"Loading"</Text> }.into_any(),
                }}
            </Stack>
        </Page>
    }
}

/// The title of a sub-page.
fn part_title(part: MachinePart) -> &'static str {
    match part {
        MachinePart::Details => "Details",
        MachinePart::Exercises => "Exercises",
        MachinePart::Weights => "Weights",
        MachinePart::Fields => "Settings",
        MachinePart::Codes => "Codes",
    }
}

/// Maker and model joined by a dot, `None` when neither is set.
fn make_model(machine: &Machine) -> Option<String> {
    let text = [machine.maker.as_deref(), machine.model.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" \u{b7} ");
    (!text.is_empty()).then_some(text)
}

/// "5.0–100.0 kg, 20 values" for a weight list.
fn weights_summary(machine: &Machine) -> String {
    let values = machine.weights.values();
    match (values.first(), values.last()) {
        (Some(first), Some(last)) => {
            let first = format_kg(*first);
            format!(
                "{}\u{2013}{}, {} values",
                first.trim_end_matches(" kg"),
                format_kg(*last),
                values.len()
            )
        }
        _ => "None yet".to_string(),
    }
}

/// The names of the linked exercises, or "None yet".
fn exercises_summary(machine: &Machine, all: &[Exercise]) -> String {
    let names = machine
        .exercises
        .iter()
        .filter_map(|id| all.iter().find(|e| &e.meta.id == id))
        .map(|e| e.name.clone())
        .collect::<Vec<_>>();
    if names.is_empty() {
        "None yet".to_string()
    } else {
        names.join(", ")
    }
}

/// The names of the live setting fields, with a note when settings are per exercise only.
fn fields_summary(machine: &Machine) -> String {
    let names = machine
        .setting_fields
        .iter()
        .filter(|f| !f.is_deleted())
        .map(|f| f.name.clone())
        .collect::<Vec<_>>();
    let mut text = if names.is_empty() {
        "None yet".to_string()
    } else {
        names.join(", ")
    };
    if machine.per_exercise_only {
        text.push_str(" \u{b7} per exercise");
    }
    text
}

/// "1 QR text, 2 numbers", or "None yet".
fn codes_summary(machine: &Machine) -> String {
    let shown = codes::displayed_identifiers(&machine.identifiers);
    let qr = shown
        .iter()
        .filter(|i| matches!(i, Identifier::QrText(_)))
        .count();
    let numbers = shown.len() - qr;
    let mut parts = Vec::new();
    if qr > 0 {
        parts.push(format!("{qr} QR text"));
    }
    if numbers > 0 {
        parts.push(format!(
            "{numbers} number{}",
            if numbers == 1 { "" } else { "s" }
        ));
    }
    if parts.is_empty() {
        "None yet".to_string()
    } else {
        parts.join(", ")
    }
}

/// The title, the five rows and the red row of a loaded machine.
#[component]
fn Hub(ctx: Ctx) -> impl IntoView {
    let id = machine_id().unwrap_or_else(|| RecordId::new(""));
    let removing = RwSignal::new(false);
    let (title, overline) = ctx
        .machine
        .get_untracked()
        .map(|m| (m.name.clone(), make_model(&m)))
        .unwrap_or_default();
    let summary = move |text: fn(&Machine, &[Exercise]) -> String| {
        Signal::derive(move || {
            ctx.machine
                .get()
                .map(|m| text(&m, &ctx.exercises.get()))
                .unwrap_or_default()
        })
    };
    let row = {
        let id = id.clone();
        move |part: MachinePart, title: &'static str, icon: IconName, value: Signal<String>| {
            let id = id.clone();
            view! {
                <MenuRow
                    title=title
                    icon=icon
                    value=value
                    on_press=Callback::new(move |()| {
                        navigate(Screen::MachinePart(id.clone(), part))
                    })
                />
            }
        }
    };
    let details = Signal::derive(move || {
        ctx.machine
            .get()
            .and_then(|m| make_model(&m))
            .unwrap_or_else(|| "Not set".to_string())
    });
    let remove = Callback::new(move |()| {
        removing.set(false);
        let Some(machine) = ctx.machine.get_untracked() else {
            return;
        };
        let state = ctx.state.get_value();
        wasm_bindgen_futures::spawn_local(async move {
            let now = state.clock.now();
            match state
                .repository::<Machine>()
                .soft_delete(&machine.meta.id, now)
                .await
            {
                Ok(()) => back(),
                Err(e) => ctx.fail(e.to_string()),
            }
        });
    });
    let actions = vec![
        DialogAction::new(
            "Cancel",
            ButtonVariant::Plain,
            Callback::new(move |()| removing.set(false)),
        ),
        DialogAction::new("Remove", ButtonVariant::Danger, remove),
    ];
    view! {
        <Stack gap=Gap::Large>
            <PageTitle title=title overline=overline.unwrap_or_default() />
            <MenuGroup>
                {row(MachinePart::Details, "Details", IconName::Pencil, details)}
                {row(
                    MachinePart::Exercises,
                    "Exercises",
                    IconName::Dumbbell,
                    summary(exercises_summary),
                )}
                {row(
                    MachinePart::Weights,
                    "Weights",
                    IconName::Plates,
                    summary(|m, _| weights_summary(m)),
                )}
                {row(
                    MachinePart::Fields,
                    "Settings",
                    IconName::Sliders,
                    summary(|m, _| fields_summary(m)),
                )}
                {row(
                    MachinePart::Codes,
                    "Codes",
                    IconName::Tag,
                    summary(|m, _| codes_summary(m)),
                )}
            </MenuGroup>
            <MenuGroup>
                <MenuRow
                    title="Remove machine"
                    icon=IconName::Trash
                    tone=RowTone::Danger
                    on_press=Callback::new(move |()| removing.set(true))
                />
            </MenuGroup>
        </Stack>
        <Show when=move || removing.get()>
            <Dialog title="Remove this machine?" actions=actions.clone()>
                <Text>{move || ctx.machine.get().map(|m| m.name).unwrap_or_default()}</Text>
                <Text>"Logged sets keep their history."</Text>
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::kinds::MachineType;
    use pumpen_core::record::{RecordMeta, Timestamp};
    use pumpen_core::settings::{SettingField, SettingKind};
    use pumpen_core::units::Grams;
    use pumpen_core::weights::generate_kg;

    pub(super) fn machine() -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new("m"), Timestamp(1)),
            gym: RecordId::new("g"),
            name: "Leg press".into(),
            maker: Some("Technogym".into()),
            model: Some("Selection 700".into()),
            machine_type: MachineType::Other,
            exercises: Vec::new(),
            identifiers: Vec::new(),
            weights: generate_kg(Grams::new(5000), Grams::new(5000), 20).unwrap(),
            setting_fields: Vec::new(),
            per_exercise_only: false,
            aliases: Vec::new(),
        }
    }

    #[test]
    fn measure_choice_round_trips() {
        for (i, (m, _)) in MEASURES.iter().enumerate() {
            assert_eq!(measure_index(*m), i);
            assert_eq!(measure_at(i), *m);
        }
        assert_eq!(measure_at(0), Measure::Weight);
        assert_eq!(measure_at(99), Measure::Weight);
        assert_eq!(measure_options(), ["Weight", "Level", "Time only"]);
    }

    #[test]
    fn make_and_model_join_with_a_dot() {
        let mut m = machine();
        assert_eq!(
            make_model(&m).as_deref(),
            Some("Technogym \u{b7} Selection 700")
        );
        m.maker = None;
        assert_eq!(make_model(&m).as_deref(), Some("Selection 700"));
        m.model = Some("  ".into());
        assert_eq!(make_model(&m), None);
    }

    #[test]
    fn summaries_read_the_stored_machine() {
        let mut m = machine();
        assert_eq!(weights_summary(&m), "5.0\u{2013}100.0 kg, 20 values");
        assert_eq!(exercises_summary(&m, &[]), "None yet");
        assert_eq!(fields_summary(&m), "None yet");
        assert_eq!(codes_summary(&m), "None yet");
        m.setting_fields.push(SettingField {
            id: RecordId::new("f"),
            name: "Seat".into(),
            kind: SettingKind::OnOff,
            deleted_at: None,
        });
        m.per_exercise_only = true;
        assert_eq!(fields_summary(&m), "Seat \u{b7} per exercise");
        m.identifiers = vec![
            Identifier::QrText("A".into()),
            Identifier::Number("7".into()),
        ];
        assert_eq!(codes_summary(&m), "1 QR text, 1 number");
    }
}
