//! Sub-page Weights: the current list, and a form that enters or generates a new one.
//! Next "Save" saves the shown form, Back asks while the form has edits.

use leptos::prelude::*;
use pumpen_core::units::Grams;
use pumpen_core::weights::{WeightList, format_kg, generate_kg, generate_lb, parse_kg};
use pumpen_ui::input::{Choice, TextField};
use pumpen_ui::layout::{Gap, Stack};
use pumpen_ui::text::Text;

use super::{Ctx, DiscardDialog, use_save_bar};
use crate::nav::back;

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

/// The current list on top, then the form of the chosen way.
#[component]
pub(super) fn Weights(ctx: Ctx) -> impl IntoView {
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
    let dirty = Signal::derive(move || {
        [start, step, count, typed]
            .into_iter()
            .any(|field| !field.get().trim().is_empty())
    });
    let save = Callback::new(move |()| {
        let result = match mode.get_untracked() {
            WeightMode::Generate => generate_list(
                unit.get_untracked(),
                &start.get_untracked(),
                &step.get_untracked(),
                &count.get_untracked(),
            ),
            WeightMode::Enter => entered_list(&typed.get_untracked()),
        };
        match result {
            Ok(list) => ctx.apply(
                "Saved",
                move |m, _| {
                    m.weights = list;
                    Ok(())
                },
                back,
            ),
            Err(message) => ctx.fail(format!("{message}. Nothing was saved.")),
        }
    });
    let asking = use_save_bar(dirty, save);
    view! {
        <Stack gap=Gap::Medium>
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
            </Show>
        </Stack>
        <DiscardDialog asking=asking />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kg(list: &WeightList) -> Vec<String> {
        list.values().iter().map(|g| format_kg(*g)).collect()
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
}
