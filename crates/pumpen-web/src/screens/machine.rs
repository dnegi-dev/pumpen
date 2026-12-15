//! Screen `machine`. Owned by task #41.
//!
//! Review and set up one machine: name, QR text and numbers, linked exercises, weight list,
//! setting fields and the "per exercise only" flag. All rules are in `pumpen-core`; this
//! screen combines `pumpen-ui` components, shows errors and saves through the repository.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::kinds::{ExerciseKind, Measure};
use pumpen_core::machine::{Identifier, Machine};
use pumpen_core::person::validate_name;
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_core::settings::{SettingField, SettingKind};
use pumpen_core::units::Grams;
use pumpen_core::weights::{WeightList, format_kg, generate_kg, generate_lb, parse_kg};
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::input::{Choice, TextField, Toggle};
use pumpen_ui::layout::{Gap, Page, Row, Stack};
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{Nav, Screen, back};
use crate::state::AppState;

/// What the user can do with a setting field in the open dialog.
#[derive(Clone, PartialEq)]
enum FieldDialog {
    Rename(RecordId),
    Remove(RecordId),
}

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

/// The handles every action of the screen shares. All of them are `Copy`.
#[derive(Clone, Copy)]
struct Ctx {
    state: StoredValue<AppState, LocalStorage>,
    machine: RwSignal<Option<Machine>>,
    exercises: RwSignal<Vec<Exercise>>,
    error: RwSignal<Option<String>>,
    saved: RwSignal<Option<String>>,
}

impl Ctx {
    /// Changes a copy of the machine and saves it. `change` returns the error to show instead
    /// of saving; `done` runs after a successful save (to clear a form).
    fn apply(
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
        self.saved.set(None);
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
                    self.saved.set(Some(notice));
                    done();
                }
                Err(e) => self.error.set(Some(e.to_string())),
            }
        });
    }

    fn fail(self, message: String) {
        self.saved.set(None);
        self.error.set(Some(message));
    }
}

/// The Machine screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = use_context::<AppState>().expect("the shell provides AppState");
    let id = use_context::<Nav>().and_then(|nav| match nav.screen().get_untracked() {
        Screen::Machine(id) => Some(id),
        _ => None,
    });
    let ctx = Ctx {
        state: StoredValue::new_local(state),
        machine: RwSignal::new(None),
        exercises: RwSignal::new(Vec::new()),
        error: RwSignal::new(None),
        saved: RwSignal::new(None),
    };
    let loaded = RwSignal::new(false);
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
        loaded.set(true);
    });

    view! {
        <Page scroll=true>
            <Stack>
                {move || ctx.error.get().map(|message| view! { <Banner message=message /> })}
                {move || ctx.saved.get().map(|message| view! { <Banner message=message /> })}
                {move || match (ctx.machine.get(), loaded.get()) {
                    (Some(_), _) => view! { <Content ctx=ctx /> }.into_any(),
                    (None, true) => view! {
                        <Heading level=1>"Machine not found"</Heading>
                        <Text variant=TextVariant::Caption>
                            "This machine is not on this phone."
                        </Text>
                    }
                    .into_any(),
                    (None, false) => view! { <Text>"Loading"</Text> }.into_any(),
                }}
            </Stack>
        </Page>
    }
}

/// Every section of a loaded machine.
#[component]
fn Content(ctx: Ctx) -> impl IntoView {
    let title = move || ctx.machine.get().map(|m| m.name).unwrap_or_default();
    let make_model = move || {
        ctx.machine
            .get()
            .map(|m| {
                [m.maker, m.model]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default()
    };
    let per_exercise =
        Signal::derive(move || ctx.machine.get().is_some_and(|m| m.per_exercise_only));
    view! {
        <Stack gap=Gap::Large>
            <Stack gap=Gap::Small>
                <Heading level=1>{title}</Heading>
                {move || {
                    let text = make_model();
                    (!text.is_empty())
                        .then(|| view! { <Text variant=TextVariant::Caption>{text}</Text> })
                }}
            </Stack>
            <NameSection ctx=ctx />
            <Identifiers ctx=ctx />
            <Exercises ctx=ctx />
            <Weights ctx=ctx />
            <Fields ctx=ctx />
            <Toggle
                label="Settings are per exercise only"
                checked=per_exercise
                on_change=Callback::new(move |on| {
                    ctx.apply(
                        "Saved",
                        move |m, _| {
                            m.per_exercise_only = on;
                            Ok(())
                        },
                        || {},
                    );
                })
            />
        </Stack>
    }
}

/// Rename the machine, or remove it after asking.
#[component]
fn NameSection(ctx: Ctx) -> impl IntoView {
    let name = RwSignal::new(
        ctx.machine
            .get_untracked()
            .map(|m| m.name)
            .unwrap_or_default(),
    );
    let removing = RwSignal::new(false);
    let save = Callback::new(move |()| {
        let typed = name.get_untracked();
        let Some(mut machine) = ctx.machine.get_untracked() else {
            return;
        };
        let state = ctx.state.get_value();
        ctx.error.set(None);
        ctx.saved.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let all = state
                .repository::<Machine>()
                .list()
                .await
                .unwrap_or_default();
            if let Err(message) = rename_machine(&mut machine, &typed, &all) {
                ctx.fail(message);
                return;
            }
            machine.meta.touch(state.clock.now());
            match state.repository::<Machine>().put(&machine).await {
                Ok(()) => {
                    name.set(machine.name.clone());
                    ctx.machine.set(Some(machine));
                    ctx.saved.set(Some("Saved".to_string()));
                }
                Err(e) => ctx.fail(e.to_string()),
            }
        });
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
        DialogAction::new("Remove", ButtonVariant::Primary, remove),
        DialogAction::new(
            "Cancel",
            ButtonVariant::Plain,
            Callback::new(move |()| removing.set(false)),
        ),
    ];
    view! {
        <Stack gap=Gap::Small>
            <Heading level=2>"Name"</Heading>
            <TextField label="Name" value=name on_input=Callback::new(move |v| name.set(v)) />
            <Button label="Save" on_press=save />
            <Button
                label="Remove machine"
                variant=ButtonVariant::Plain
                on_press=Callback::new(move |()| removing.set(true))
            />
        </Stack>
        <Show when=move || removing.get()>
            <Dialog title="Remove this machine?" actions=actions.clone()>
                <Text>
                    {move || ctx.machine.get().map(|m| m.name).unwrap_or_default()}
                </Text>
                <Text>"Logged sets keep their history."</Text>
            </Dialog>
        </Show>
    }
}

/// Renames `machine` to `typed`, checked against the other machines of its gym.
fn rename_machine(machine: &mut Machine, typed: &str, all: &[Machine]) -> Result<(), String> {
    let same_gym: Vec<Machine> = all
        .iter()
        .filter(|m| m.gym == machine.gym)
        .cloned()
        .collect();
    machine.name = validate_name(typed, &same_gym, Some(&machine.meta.id))
        .map_err(|e| format!("The name is not valid: {e}."))?;
    Ok(())
}

/// The raw QR text with a copy action, and the machine numbers.
#[component]
fn Identifiers(ctx: Ctx) -> impl IntoView {
    let items = move || {
        ctx.machine
            .get()
            .map(|m| displayed_identifiers(&m.identifiers))
            .unwrap_or_default()
    };
    view! {
        <Stack gap=Gap::Small>
            <Heading level=2>"QR text and numbers"</Heading>
            {move || {
                let list = items();
                if list.is_empty() {
                    view! {
                        <Text variant=TextVariant::Caption>
                            "No QR text or machine number is linked yet."
                        </Text>
                    }
                    .into_any()
                } else {
                    list.into_iter()
                        .map(|identifier| identifier_row(ctx, identifier))
                        .collect_view()
                        .into_any()
                }
            }}
        </Stack>
    }
}

/// The identifiers to show: trimmed, each once (the first of equal ones), in stored order.
fn displayed_identifiers(identifiers: &[Identifier]) -> Vec<Identifier> {
    let mut shown: Vec<Identifier> = Vec::new();
    for identifier in identifiers {
        let identifier = identifier.clone().normalized();
        if !shown.contains(&identifier) {
            shown.push(identifier);
        }
    }
    shown
}

/// The notice after copying `text`: names its first 30 characters.
fn copied_notice(text: &str) -> String {
    let mut head: String = text.chars().take(30).collect();
    if text.chars().count() > 30 {
        head.push('\u{2026}');
    }
    format!("Copied: {head}")
}

fn identifier_row(ctx: Ctx, identifier: Identifier) -> impl IntoView {
    match identifier {
        Identifier::QrText(text) => {
            let copy = text.clone();
            view! {
                <Stack gap=Gap::Small>
                    <Text variant=TextVariant::Caption>"QR text"</Text>
                    <Text>{text}</Text>
                    <Button
                        label="Copy"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| copy_to_clipboard(ctx, copy.clone()))
                    />
                </Stack>
            }
            .into_any()
        }
        Identifier::Number(number) => view! {
            <Row gap=Gap::Small>
                <Text variant=TextVariant::Caption>"Machine number"</Text>
                <Text>{number}</Text>
            </Row>
        }
        .into_any(),
    }
}

/// Puts `text` on the clipboard and says so, or shows why not.
fn copy_to_clipboard(ctx: Ctx, text: String) {
    wasm_bindgen_futures::spawn_local(async move {
        let promise = web_sys::window().map(|w| w.navigator().clipboard().write_text(&text));
        let result = match promise {
            Some(p) => wasm_bindgen_futures::JsFuture::from(p).await.is_ok(),
            None => false,
        };
        if result {
            ctx.error.set(None);
            ctx.saved.set(Some(copied_notice(&text)));
        } else {
            ctx.fail("The text could not be copied. Select it and copy it by hand.".to_string());
        }
    });
}

/// Exercises linked to the machine: add by picking one or creating one.
#[component]
fn Exercises(ctx: Ctx) -> impl IntoView {
    let new_name = RwSignal::new(String::new());
    let new_measure = RwSignal::new(0usize);
    // An exercise whose measure the user wants to change, and the measure, until confirmed.
    let change: RwSignal<Option<(RecordId, Measure)>> = RwSignal::new(None);
    let linked = move || {
        let ids = ctx.machine.get().map(|m| m.exercises).unwrap_or_default();
        let all = ctx.exercises.get();
        ids.into_iter()
            .map(|id| {
                all.iter().find(|e| e.meta.id == id).map_or_else(
                    || (id.clone(), "Missing exercise".to_string(), None),
                    |e| (id.clone(), e.name.clone(), Some(e.measure)),
                )
            })
            .collect::<Vec<_>>()
    };
    let confirm_change = Callback::new(move |()| {
        let Some((id, measure)) = change.get_untracked() else {
            return;
        };
        change.set(None);
        let Some(mut exercise) = ctx
            .exercises
            .get_untracked()
            .into_iter()
            .find(|e| e.meta.id == id)
        else {
            return;
        };
        let state = ctx.state.get_value();
        exercise.measure = measure;
        exercise.meta.touch(state.clock.now());
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = state.exercises().put(&exercise).await {
                return ctx.fail(e.to_string());
            }
            ctx.error.set(None);
            ctx.saved.set(Some("Measure changed".to_string()));
            ctx.exercises.update(|all| {
                if let Some(slot) = all.iter_mut().find(|e| e.meta.id == exercise.meta.id) {
                    *slot = exercise;
                }
            });
        });
    });
    // Live exercises that are not linked yet, as (id, name).
    let free = Memo::new(move |_| {
        let ids = ctx.machine.get().map(|m| m.exercises).unwrap_or_default();
        ctx.exercises
            .get()
            .into_iter()
            .filter(|e| !e.meta.is_deleted() && !ids.contains(&e.meta.id))
            .map(|e| (e.meta.id, e.name))
            .collect::<Vec<_>>()
    });
    let names = Signal::derive(move || free.get().into_iter().map(|(_, n)| n).collect());
    let pick = Callback::new(move |index: usize| {
        if let Some((id, _)) = free.get_untracked().get(index).cloned() {
            ctx.apply(
                "Exercise added",
                move |m, _| {
                    m.exercises.push(id);
                    Ok(())
                },
                || {},
            );
        }
    });
    let create = Callback::new(move |()| {
        let state = ctx.state.get_value();
        let existing = ctx.exercises.get_untracked();
        let name = match validate_name(&new_name.get_untracked(), &existing, None) {
            Ok(name) => name,
            Err(e) => return ctx.fail(e.to_string()),
        };
        let exercise = Exercise {
            meta: RecordMeta::new(state.ids.new_id(), state.clock.now()),
            name,
            kind: ExerciseKind::Machine,
            measure: measure_at(new_measure.get_untracked()),
            aliases: Vec::new(),
        };
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = state.exercises().put(&exercise).await {
                return ctx.fail(e.to_string());
            }
            let id = exercise.meta.id.clone();
            ctx.exercises.update(|all| all.push(exercise));
            ctx.apply(
                "Exercise created and added",
                move |m, _| {
                    m.exercises.push(id);
                    Ok(())
                },
                move || new_name.set(String::new()),
            );
        });
    });
    view! {
        <Stack gap=Gap::Small>
            <Heading level=2>"Exercises"</Heading>
            {move || {
                let items = linked();
                if items.is_empty() {
                    view! {
                        <Text variant=TextVariant::Caption>
                            "No exercise is linked to this machine yet."
                        </Text>
                    }
                    .into_any()
                } else {
                    view! {
                        <List>
                            {items
                                .into_iter()
                                .map(|(id, name, measure)| {
                                    let subtitle = measure
                                        .map(|m| MEASURES[measure_index(m)].1.to_string())
                                        .unwrap_or_default();
                                    view! {
                                        <ListItem
                                            title=name
                                            subtitle=subtitle
                                            on_press=Callback::new(|()| {})
                                        >
                                            <Choice
                                                options=Signal::derive(measure_options)
                                                selected=Signal::derive(move || {
                                                    measure.map(measure_index)
                                                })
                                                on_select=Callback::new(move |i: usize| {
                                                    let next = measure_at(i);
                                                    if Some(next) != measure {
                                                        change.set(Some((id.clone(), next)));
                                                    }
                                                })
                                            />
                                        </ListItem>
                                    }
                                })
                                .collect_view()}
                        </List>
                    }
                    .into_any()
                }
            }}
            <Show when=move || !free.get().is_empty()>
                <Text variant=TextVariant::Caption>"Add an existing exercise"</Text>
                <Choice options=names selected=Signal::derive(|| None::<usize>) on_select=pick />
            </Show>
            <TextField
                label="New exercise"
                value=new_name
                on_input=Callback::new(move |text| new_name.set(text))
            />
            <Text variant=TextVariant::Caption>"Measured by"</Text>
            <Choice
                options=Signal::derive(measure_options)
                selected=Signal::derive(move || Some(new_measure.get()))
                on_select=Callback::new(move |i: usize| new_measure.set(i))
            />
            <Show when=move || change.get().is_some()>
                <Dialog
                    title="Change how it is measured?"
                    actions=vec![
                        DialogAction::new(
                            "Cancel",
                            ButtonVariant::Plain,
                            Callback::new(move |()| change.set(None)),
                        ),
                        DialogAction::new("Change", ButtonVariant::Primary, confirm_change),
                    ]
                >
                    <Text>
                        "Old sets keep the values they were logged with. New sets use the new measure."
                    </Text>
                </Dialog>
            </Show>
            <Button label="Create and add" variant=ButtonVariant::Plain on_press=create />
        </Stack>
    }
}

/// Which way a weight list is built.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WeightMode {
    Generate,
    Enter,
}

const UNIT_KG: usize = 0;

/// Generates a weight list from a start, a step and a count. Pounds are read as thousandths
/// of a pound, so `10` lb is `10_000`.
fn generate_list(unit: usize, start: &str, step: &str, count: &str) -> Result<WeightList, String> {
    let start = parse_kg(start).map_err(|e| format!("Start: {e}"))?;
    let step = parse_kg(step).map_err(|e| format!("Step: {e}"))?;
    let count: usize = count
        .trim()
        .parse()
        .map_err(|_| "Count: enter a whole number".to_string())?;
    let list = if unit == UNIT_KG {
        generate_kg(start, step, count)
    } else {
        generate_lb(start.get(), step.get(), count)
    };
    list.map_err(|e| e.to_string())
}

/// Reads weights typed one by one, separated by spaces or semicolons.
fn entered_list(text: &str) -> Result<WeightList, String> {
    let values = text
        .split(|c: char| c.is_whitespace() || c == ';')
        .filter(|part| !part.is_empty())
        .enumerate()
        .map(|(i, part)| parse_kg(part).map_err(|e| format!("Value {} ({part}): {e}", i + 1)))
        .collect::<Result<Vec<Grams>, String>>()?;
    WeightList::from_values(values).map_err(|e| e.to_string())
}

/// The first values, the last value and the count, for example `5 kg, 10 kg, 15 kg ... 100 kg`.
fn preview(list: &WeightList) -> String {
    let values = list.values();
    let head = values
        .iter()
        .take(3)
        .map(|g| format_kg(*g))
        .collect::<Vec<_>>()
        .join(", ");
    let n = values.len();
    match values.last() {
        Some(last) if n > 3 => format!("{head} \u{2026} {} ({n} values)", format_kg(*last)),
        _ => format!("{head} ({n} values)"),
    }
}

/// The weight list: shown, generated or entered.
#[component]
fn Weights(ctx: Ctx) -> impl IntoView {
    let mode = RwSignal::new(WeightMode::Generate);
    let unit = RwSignal::new(UNIT_KG);
    let start = RwSignal::new(String::new());
    let step = RwSignal::new(String::new());
    let count = RwSignal::new(String::new());
    let typed = RwSignal::new(String::new());

    let current = move || {
        ctx.machine
            .get()
            .map(|m| preview(&m.weights))
            .unwrap_or_default()
    };
    let mode_index = Signal::derive(move || {
        Some(match mode.get() {
            WeightMode::Generate => 0,
            WeightMode::Enter => 1,
        })
    });
    let unit_index = Signal::derive(move || Some(unit.get()));
    let save_list = move |result: Result<WeightList, String>| match result {
        Ok(list) => ctx.apply(
            "Weight list saved",
            move |m, _| {
                m.weights = list;
                Ok(())
            },
            || {},
        ),
        Err(message) => ctx.fail(format!("{message}. Nothing was saved.")),
    };
    view! {
        <Stack gap=Gap::Small>
            <Heading level=2>"Weights"</Heading>
            <Text>{current}</Text>
            <Choice
                options=vec!["Generate".to_string(), "Enter values".to_string()]
                selected=mode_index
                on_select=Callback::new(move |i| {
                    mode.set(if i == 0 { WeightMode::Generate } else { WeightMode::Enter })
                })
            />
            <Show
                when=move || mode.get() == WeightMode::Generate
                fallback=move || {
                    view! {
                        <TextField
                            label="Weights in kg, in ascending order"
                            placeholder="5 10 15 20"
                            inputmode="decimal"
                            value=typed
                            on_input=Callback::new(move |text| typed.set(text))
                        />
                        <Button
                            label="Save weights"
                            on_press=Callback::new(move |()| {
                                save_list(entered_list(&typed.get_untracked()))
                            })
                        />
                    }
                }
            >
                <Choice
                    options=vec!["kg".to_string(), "lb".to_string()]
                    selected=unit_index
                    on_select=Callback::new(move |i| unit.set(i))
                />
                <TextField
                    label="Start"
                    inputmode="decimal"
                    value=start
                    on_input=Callback::new(move |text| start.set(text))
                />
                <TextField
                    label="Step"
                    inputmode="decimal"
                    value=step
                    on_input=Callback::new(move |text| step.set(text))
                />
                <TextField
                    label="Number of values"
                    inputmode="numeric"
                    value=count
                    on_input=Callback::new(move |text| count.set(text))
                />
                <Button
                    label="Generate and save"
                    on_press=Callback::new(move |()| {
                        save_list(generate_list(
                            unit.get_untracked(),
                            &start.get_untracked(),
                            &step.get_untracked(),
                            &count.get_untracked(),
                        ))
                    })
                />
            </Show>
        </Stack>
    }
}

/// The kinds a new setting field can have, in the order of the chips.
const KIND_NAMES: [&str; 4] = ["Number", "Letter", "On/off", "List"];

/// Builds the kind of a new field from the chip and the range texts.
fn build_kind(kind: usize, min: &str, max: &str, options: &str) -> Result<SettingKind, String> {
    let (min, max) = (min.trim(), max.trim());
    match kind {
        0 => {
            let number = |text: &str, what: &str| {
                text.parse::<i32>()
                    .map_err(|_| format!("{what}: enter a whole number"))
            };
            SettingKind::new_number(number(min, "From")?, number(max, "To")?)
                .map_err(|e| e.to_string())
        }
        1 => {
            let letter = |text: &str, what: &str| {
                let mut chars = text.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) if c.is_ascii_alphabetic() => Ok(c.to_ascii_uppercase()),
                    _ => Err(format!("{what}: enter one letter")),
                }
            };
            SettingKind::new_letter(letter(min, "From")?, letter(max, "To")?)
                .map_err(|e| e.to_string())
        }
        2 => Ok(SettingKind::OnOff),
        _ => SettingKind::new_choice(
            options
                .split(',')
                .map(|o| o.trim().to_string())
                .filter(|o| !o.is_empty())
                .collect(),
        )
        .map_err(|e| e.to_string()),
    }
}

/// A field's kind in words: `Number 1-12`, `Letter A-F`, `On/off`, `List: 3 options`.
fn kind_text(kind: &SettingKind) -> String {
    match kind {
        SettingKind::Number { min, max } => format!("Number {min}\u{2013}{max}"),
        SettingKind::Letter { min, max } => format!("Letter {min}\u{2013}{max}"),
        SettingKind::OnOff => "On/off".to_string(),
        SettingKind::Choice { options } => format!("List: {} options", options.len()),
    }
}

/// A trimmed field name that is not empty and not used by another live field.
fn field_name(
    text: &str,
    fields: &[SettingField],
    ignoring: Option<&RecordId>,
) -> Result<String, String> {
    let name = text.trim();
    if name.is_empty() {
        return Err("Enter a name for the field".to_string());
    }
    let taken = fields
        .iter()
        .filter(|f| !f.is_deleted() && Some(&f.id) != ignoring)
        .any(|f| f.name.to_lowercase() == name.to_lowercase());
    if taken {
        Err("A field with this name already exists".to_string())
    } else {
        Ok(name.to_string())
    }
}

/// Setting fields: list, add, rename, remove.
#[component]
fn Fields(ctx: Ctx) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let kind = RwSignal::new(0_usize);
    let min = RwSignal::new(String::new());
    let max = RwSignal::new(String::new());
    let options = RwSignal::new(String::new());
    let dialog: RwSignal<Option<FieldDialog>> = RwSignal::new(None);
    let renamed = RwSignal::new(String::new());

    let live = move || {
        ctx.machine
            .get()
            .map(|m| {
                m.setting_fields
                    .into_iter()
                    .filter(|f| !f.is_deleted())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    let kind_index = Signal::derive(move || Some(kind.get()));
    let add = Callback::new(move |()| {
        let built = build_kind(
            kind.get_untracked(),
            &min.get_untracked(),
            &max.get_untracked(),
            &options.get_untracked(),
        );
        let text = name.get_untracked();
        ctx.apply(
            "Field added",
            move |m, state| {
                let name = field_name(&text, &m.setting_fields, None)?;
                m.setting_fields.push(SettingField {
                    id: state.ids.new_id(),
                    name,
                    kind: built?,
                    deleted_at: None,
                });
                Ok(())
            },
            move || {
                name.set(String::new());
                min.set(String::new());
                max.set(String::new());
                options.set(String::new());
            },
        );
    });
    let close = Callback::new(move |()| dialog.set(None));

    view! {
        <Stack gap=Gap::Small>
            <Heading level=2>"Setting fields"</Heading>
            {move || {
                let fields = live();
                if fields.is_empty() {
                    view! {
                        <Text variant=TextVariant::Caption>"No setting fields yet."</Text>
                    }
                    .into_any()
                } else {
                    view! {
                        <List>
                            {fields
                                .into_iter()
                                .map(|field| {
                                    let rename_id = field.id.clone();
                                    let remove_id = field.id.clone();
                                    let current = field.name.clone();
                                    view! {
                                        <ListItem
                                            title=field.name
                                            subtitle=kind_text(&field.kind)
                                            on_press=Callback::new(|()| {})
                                        >
                                            <Button
                                                label="Rename"
                                                variant=ButtonVariant::Plain
                                                on_press=Callback::new(move |()| {
                                                    renamed.set(current.clone());
                                                    dialog.set(Some(FieldDialog::Rename(rename_id.clone())));
                                                })
                                            />
                                            <Button
                                                label="Remove"
                                                variant=ButtonVariant::Plain
                                                on_press=Callback::new(move |()| {
                                                    dialog.set(Some(FieldDialog::Remove(remove_id.clone())));
                                                })
                                            />
                                        </ListItem>
                                    }
                                })
                                .collect_view()}
                        </List>
                    }
                    .into_any()
                }
            }}
            <Text variant=TextVariant::Caption>"Add a field"</Text>
            <TextField
                label="Name"
                value=name
                on_input=Callback::new(move |text| name.set(text))
            />
            <Choice
                options=KIND_NAMES.map(String::from).to_vec()
                selected=kind_index
                on_select=Callback::new(move |i| kind.set(i))
            />
            <Show when=move || kind.get() == 3>
                <TextField
                    label="Options, separated by commas"
                    value=options
                    on_input=Callback::new(move |text| options.set(text))
                />
            </Show>
            <Show when=move || kind.get() < 2>
                <TextField
                    label="From"
                    value=min
                    on_input=Callback::new(move |text| min.set(text))
                />
                <TextField
                    label="To"
                    value=max
                    on_input=Callback::new(move |text| max.set(text))
                />
            </Show>
            <Button label="Add field" on_press=add />
            {move || {
                dialog
                    .get()
                    .map(|open| match open {
                        FieldDialog::Rename(id) => {
                            let save = Callback::new(move |()| {
                                let id = id.clone();
                                let text = renamed.get_untracked();
                                ctx.apply(
                                    "Field renamed",
                                    move |m, _| {
                                        let name = field_name(&text, &m.setting_fields, Some(&id))?;
                                        if let Some(field) = m.setting_fields.iter_mut().find(|f| f.id == id) {
                                            field.rename(name);
                                        }
                                        Ok(())
                                    },
                                    move || dialog.set(None),
                                );
                            });
                            view! {
                                <Dialog
                                    title="Rename field"
                                    actions=vec![
                                        DialogAction::new("Cancel", ButtonVariant::Plain, close),
                                        DialogAction::new("Save", ButtonVariant::Primary, save),
                                    ]
                                >
                                    <TextField
                                        label="Name"
                                        value=renamed
                                        on_input=Callback::new(move |text| renamed.set(text))
                                    />
                                </Dialog>
                            }
                            .into_any()
                        }
                        FieldDialog::Remove(id) => {
                            let remove = Callback::new(move |()| {
                                let id = id.clone();
                                ctx.apply(
                                    "Field removed",
                                    move |m, state| {
                                        let now = state.clock.now();
                                        if let Some(field) = m.setting_fields.iter_mut().find(|f| f.id == id) {
                                            field.soft_delete(now);
                                        }
                                        Ok(())
                                    },
                                    move || dialog.set(None),
                                );
                            });
                            view! {
                                <Dialog
                                    title="Remove field"
                                    actions=vec![
                                        DialogAction::new("Cancel", ButtonVariant::Plain, close),
                                        DialogAction::new("Remove", ButtonVariant::Danger, remove),
                                    ]
                                >
                                    <Text>
                                        "Values saved for this field are kept in old workouts."
                                    </Text>
                                </Dialog>
                            }
                            .into_any()
                        }
                    })
            }}
        </Stack>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kg(list: &WeightList) -> Vec<String> {
        list.values().iter().map(|g| format_kg(*g)).collect()
    }

    #[test]
    fn a_qr_text_stored_twice_shows_once() {
        let shown = displayed_identifiers(&[
            Identifier::QrText("ABC".into()),
            Identifier::Number("7".into()),
            Identifier::QrText("ABC  ".into()),
        ]);
        assert_eq!(
            shown,
            vec![
                Identifier::QrText("ABC".into()),
                Identifier::Number("7".into())
            ]
        );
    }

    #[test]
    fn different_qr_texts_each_show_once_in_order() {
        let shown = displayed_identifiers(&[
            Identifier::QrText("B".into()),
            Identifier::QrText("A".into()),
        ]);
        assert_eq!(
            shown,
            vec![
                Identifier::QrText("B".into()),
                Identifier::QrText("A".into())
            ]
        );
    }

    #[test]
    fn the_copy_notice_names_the_first_30_characters() {
        assert_eq!(copied_notice("short"), "Copied: short");
        let long = "x".repeat(40);
        assert_eq!(
            copied_notice(&long),
            format!("Copied: {}\u{2026}", "x".repeat(30))
        );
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
    fn generates_kg_five_to_one_hundred() {
        let list = generate_list(0, "5", "5", "20").unwrap();
        assert_eq!(list.values().len(), 20);
        assert_eq!(
            preview(&list),
            "5.0 kg, 10.0 kg, 15.0 kg \u{2026} 100.0 kg (20 values)"
        );
    }

    #[test]
    fn generates_lb_stack_in_kg() {
        let list = generate_list(1, "10", "10", "5").unwrap();
        assert_eq!(&kg(&list)[..3], ["4.5 kg", "9.1 kg", "13.6 kg"]);
    }

    #[test]
    fn rejects_bad_generator_input() {
        assert!(generate_list(0, "x", "5", "3").is_err());
        assert!(generate_list(0, "5", "5", "many").is_err());
        assert!(generate_list(0, "5", "0", "3").is_err());
        assert!(generate_list(0, "5", "5", "0").is_err());
    }

    #[test]
    fn entered_values_must_ascend() {
        assert!(entered_list("5 10 15").is_ok());
        assert!(entered_list("2,5; 5").is_ok());
        assert!(entered_list("10 5").is_err());
        assert!(entered_list("5 5").is_err());
        assert!(entered_list("   ").is_err());
        assert!(entered_list("5 abc").is_err());
    }

    #[test]
    fn builds_number_and_letter_kinds() {
        assert_eq!(
            build_kind(0, "1", "12", ""),
            Ok(SettingKind::Number { min: 1, max: 12 })
        );
        assert_eq!(
            build_kind(1, "a", "F", ""),
            Ok(SettingKind::Letter { min: 'A', max: 'F' })
        );
        assert_eq!(build_kind(2, "", "", ""), Ok(SettingKind::OnOff));
        assert!(build_kind(0, "12", "1", "").is_err());
        assert!(build_kind(1, "AB", "F", "").is_err());
        assert!(build_kind(1, "F", "A", "").is_err());
    }

    #[test]
    fn builds_a_list_kind_from_comma_separated_options() {
        assert_eq!(
            build_kind(3, "", "", "Manual, Hills, Fat burn"),
            Ok(SettingKind::Choice {
                options: vec!["Manual".into(), "Hills".into(), "Fat burn".into()]
            })
        );
        assert!(build_kind(3, "", "", "Manual").is_err());
        assert!(build_kind(3, "", "", "Hills, hills").is_err());
        assert!(build_kind(3, "", "", "").is_err());
    }

    #[test]
    fn field_names_are_unique_among_live_fields() {
        let field = |name: &str, deleted: bool| SettingField {
            id: RecordId::new(name),
            name: name.to_string(),
            kind: SettingKind::OnOff,
            deleted_at: deleted.then_some(pumpen_core::record::Timestamp(1)),
        };
        let fields = vec![field("Seat", false), field("Back", true)];
        assert!(field_name("seat", &fields, None).is_err());
        assert!(field_name("Seat", &fields, Some(&RecordId::new("Seat"))).is_ok());
        assert!(field_name("Back", &fields, None).is_ok());
        assert!(field_name("  ", &fields, None).is_err());
    }

    #[test]
    fn kinds_read_in_words() {
        assert_eq!(
            kind_text(&SettingKind::Number { min: 1, max: 12 }),
            "Number 1\u{2013}12"
        );
        assert_eq!(kind_text(&SettingKind::OnOff), "On/off");
        assert_eq!(
            kind_text(&SettingKind::Choice {
                options: vec!["a".into(), "b".into(), "c".into()]
            }),
            "List: 3 options"
        );
    }
}
