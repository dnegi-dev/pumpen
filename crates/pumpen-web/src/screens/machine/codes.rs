//! Sub-page Codes: the QR texts and machine numbers. A row copies its text and
//! says so in the toast; a separate bin button per row removes the code after a Dialog asks.

use leptos::prelude::*;
use pumpen_core::machine::{Identifier, unlink_identifier};
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::menu::{MenuGroup, SplitMenuRow};
use pumpen_ui::text::{ButtonVariant, Text};

use super::Ctx;
use crate::nav::show_toast;

/// The identifiers to show: trimmed, each once (the first of equal ones), in stored order.
pub(super) fn displayed_identifiers(identifiers: &[Identifier]) -> Vec<Identifier> {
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
            show_toast(copied_notice(&text));
        } else {
            ctx.fail("The text could not be copied. Select it and copy it by hand.".to_string());
        }
    });
}

/// The warning of the remove dialog: stronger when `last` is the only code left.
fn remove_warning(last: bool) -> &'static str {
    if last {
        "This is the last code. The machine can no longer be found by scanning."
    } else {
        "A scan of this code will no longer find this machine."
    }
}

/// The list of codes, or a hint when there is none.
#[component]
pub(super) fn Codes(ctx: Ctx) -> impl IntoView {
    let removing: RwSignal<Option<Identifier>> = RwSignal::new(None);
    let items = move || {
        ctx.machine
            .get()
            .map(|m| displayed_identifiers(&m.identifiers))
            .unwrap_or_default()
    };
    view! {
        {move || {
            let list = items();
            if list.is_empty() {
                view! {
                    <EmptyState
                        title="No codes yet"
                        text="No QR text or machine number is linked yet."
                    />
                }
                .into_any()
            } else {
                let rows = list
                    .into_iter()
                    .map(|identifier| {
                        let (title, text) = match identifier {
                            Identifier::QrText(text) => ("QR text", text),
                            Identifier::Number(number) => ("Machine number", number),
                        };
                        let copy = text.clone();
                        let target = match title {
                            "QR text" => Identifier::QrText(text.clone()),
                            _ => Identifier::Number(text.clone()),
                        };
                        view! {
                            <SplitMenuRow
                                title=title
                                icon=IconName::Copy
                                value=Signal::stored(text)
                                on_press=Callback::new(move |()| {
                                    copy_to_clipboard(ctx, copy.clone())
                                })
                                side_icon=IconName::Trash
                                side_label="Remove this code"
                                on_side=Callback::new(move |()| removing.set(Some(target.clone())))
                            />
                        }
                    })
                    .collect_view();
                view! {
                    <MenuGroup footer="Tap a row to copy it. The bin removes the code.">
                        {rows}
                    </MenuGroup>
                }
                .into_any()
            }
        }}
        {move || {
            removing
                .get()
                .map(|identifier| {
                    let text = match &identifier {
                        Identifier::QrText(t) | Identifier::Number(t) => t.clone(),
                    };
                    let last = items().len() <= 1;
                    let confirm = identifier.clone();
                    view! {
                        <Dialog
                            title="Remove this code?"
                            actions=vec![
                                DialogAction::new(
                                    "Cancel",
                                    ButtonVariant::Plain,
                                    Callback::new(move |()| removing.set(None)),
                                ),
                                DialogAction::new(
                                    "Remove",
                                    ButtonVariant::Danger,
                                    Callback::new(move |()| {
                                        let confirm = confirm.clone();
                                        removing.set(None);
                                        ctx.apply(
                                            "Saved",
                                            move |machine, _| {
                                                *machine = unlink_identifier(machine, &confirm);
                                                Ok(())
                                            },
                                            || {},
                                        );
                                    }),
                                ),
                            ]
                        >
                            <Text>{text}</Text>
                            <Text>{remove_warning(last)}</Text>
                        </Dialog>
                    }
                })
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
