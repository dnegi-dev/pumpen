//! Banner and dialog components. Generic, no domain words (ADR 0010).
//!
//! Nothing here hides itself after a time: a message stays until the user acts on it.

use crate::layout::{Gap, Stack};
use crate::text::{Button, ButtonVariant, Heading, Text};
use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-banner {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: var(--pu-gap-m);
  padding: var(--pu-gap-s) var(--pu-pad);
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface-raised);
  box-shadow: inset 4px 0 0 var(--pu-accent), inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
}
.pu-banner-message {
  flex: 1 1 auto;
  min-width: 0;
}
.pu-dialog-layer {
  position: fixed;
  inset: 0;
  z-index: 1000;
  display: flex;
  align-items: center;
  justify-content: center;
  box-sizing: border-box;
  padding: var(--pu-pad);
  background: var(--pu-scrim);
  touch-action: none;
  overscroll-behavior: contain;
}
.pu-dialog {
  box-sizing: border-box;
  width: 100%;
  max-width: 28rem;
  max-height: 100%;
  overflow-y: auto;
  padding: var(--pu-gap-l) var(--pu-pad);
  border-radius: var(--pu-radius-l);
  background: var(--pu-surface-raised);
  color: var(--pu-fg);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-2);
}
.pu-dialog-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: var(--pu-gap-s);
}
.pu-dialog-actions > .pu-button {
  flex: 1 1 auto;
}
"##;

/// A message with an optional action button. Its `on_action` runs when the action is tapped.
#[component]
pub fn Banner(
    #[prop(into)] message: String,
    #[prop(optional, into)] action_label: Option<String>,
    #[prop(optional)] on_action: Option<Callback<()>>,
) -> impl IntoView {
    let press = on_action.unwrap_or_else(|| Callback::new(|()| {}));
    let action_view = action_label.map(|label| {
        view! {
            <Button label=label variant=ButtonVariant::Plain on_press=press />
        }
    });
    view! {
        <div class="pu-banner" role="status">
            <div class="pu-banner-message">
                <Text>{message}</Text>
            </div>
            {action_view}
        </div>
    }
}

/// One button of a `Dialog`.
#[derive(Clone)]
pub struct DialogAction {
    pub label: String,
    pub variant: ButtonVariant,
    pub on_press: Callback<()>,
    /// While `true` the button cannot be tapped.
    pub disabled: Signal<bool>,
}

impl DialogAction {
    /// An action with a label, an emphasis and a tap handler.
    pub fn new(label: impl Into<String>, variant: ButtonVariant, on_press: Callback<()>) -> Self {
        Self {
            label: label.into(),
            variant,
            on_press,
            disabled: Signal::default(),
        }
    }

    /// Disables the button while `disabled` is `true`.
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
}

/// A dialog that covers the page behind it: taps and scrolling do not reach the page.
/// Render it only while it is open, for example inside a `Show`.
#[component]
pub fn Dialog(
    #[prop(into)] title: String,
    #[prop(optional)] actions: Vec<DialogAction>,
    children: Children,
) -> impl IntoView {
    let buttons = actions
        .into_iter()
        .map(|action| {
            view! {
                <Button
                    label=action.label
                    variant=action.variant
                    on_press=action.on_press
                    disabled=action.disabled
                />
            }
        })
        .collect_view();
    let label = title.clone();
    view! {
        <div class="pu-dialog-layer">
            <div class="pu-dialog" role="dialog" aria-modal="true" aria-label=label>
                <Stack gap=Gap::Medium>
                    <Heading level=2>{title}</Heading>
                    {children()}
                    <div class="pu-dialog-actions">{buttons}</div>
                </Stack>
            </div>
        </div>
    }
}
