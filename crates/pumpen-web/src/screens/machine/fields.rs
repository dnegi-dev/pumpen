//! Sub-page Settings: the "per exercise only" flag and the setting fields. A row opens a
//! dialog to rename or remove the field; a disclosure holds the form that adds one.

use leptos::prelude::*;
use pumpen_core::ports::{Clock, IdSource};
use pumpen_core::record::RecordId;
use pumpen_core::settings::{SettingField, SettingKind};
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::input::{Choice, TextField, Toggle};
use pumpen_ui::layout::{Gap, Stack};
use pumpen_ui::menu::{Disclosure, MenuGroup, MenuRow};
use pumpen_ui::text::{Button, ButtonVariant, Text};

use super::Ctx;

/// What the user can do with a setting field in the open dialog.
#[derive(Clone, PartialEq)]
enum FieldDialog {
    Edit(RecordId),
    Remove(RecordId),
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

/// The toggle, the field rows and the add form.
#[component]
pub(super) fn Fields(ctx: Ctx) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let kind = RwSignal::new(0_usize);
    let min = RwSignal::new(String::new());
    let max = RwSignal::new(String::new());
    let options = RwSignal::new(String::new());
    let adding = RwSignal::new(false);
    let dialog: RwSignal<Option<FieldDialog>> = RwSignal::new(None);
    let renamed = RwSignal::new(String::new());

    let per_exercise =
        Signal::derive(move || ctx.machine.get().is_some_and(|m| m.per_exercise_only));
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
                adding.set(false);
            },
        );
    });
    let close = Callback::new(move |()| dialog.set(None));

    view! {
        <Stack gap=Gap::Large>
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
            {move || {
                let fields = live();
                if fields.is_empty() {
                    view! {
                        <EmptyState
                            title="No setting fields yet"
                            text="Add a field for each dial or lever you set on this machine."
                        />
                    }
                    .into_any()
                } else {
                    let rows = fields
                        .into_iter()
                        .map(|field| {
                            let id = field.id.clone();
                            let current = field.name.clone();
                            view! {
                                <MenuRow
                                    title=field.name
                                    value=Signal::stored(kind_text(&field.kind))
                                    on_press=Callback::new(move |()| {
                                        renamed.set(current.clone());
                                        dialog.set(Some(FieldDialog::Edit(id.clone())));
                                    })
                                />
                            }
                        })
                        .collect_view();
                    view! { <MenuGroup>{rows}</MenuGroup> }.into_any()
                }
            }}
            <Disclosure label="Add a field" open=adding>
                <Stack gap=Gap::Small>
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
                </Stack>
            </Disclosure>
        </Stack>
        {move || {
            dialog
                .get()
                .map(|open| match open {
                    FieldDialog::Edit(id) => {
                        let remove_id = id.clone();
                        let save = Callback::new(move |()| {
                            let id = id.clone();
                            let text = renamed.get_untracked();
                            ctx.apply(
                                "Saved",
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
                                title="Edit field"
                                actions=vec![
                                    DialogAction::new("Cancel", ButtonVariant::Plain, close),
                                    DialogAction::new(
                                        "Remove",
                                        ButtonVariant::Danger,
                                        Callback::new(move |()| {
                                            dialog.set(Some(FieldDialog::Remove(remove_id.clone())))
                                        }),
                                    ),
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
                                <Text>"Values saved for this field are kept in old workouts."</Text>
                            </Dialog>
                        }
                        .into_any()
                    }
                })
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
