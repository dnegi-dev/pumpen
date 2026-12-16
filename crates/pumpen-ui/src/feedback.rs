//! Banner and dialog components. Generic, no domain words (ADR 0010).
//!
//! A `Banner` and a `Dialog` stay until the user acts on them. A `Toast` is the exception: it
//! fades by itself after a short time.

use crate::layout::{Gap, Stack};
use crate::text::{Button, ButtonVariant, Heading, Text};
use leptos::prelude::*;
use std::time::Duration;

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
.pu-toast {
  position: fixed;
  left: 50%;
  bottom: calc(var(--pu-bottom-reserve, 0px) + var(--pu-gap-m));
  z-index: 700;
  box-sizing: border-box;
  max-width: min(28rem, calc(100% - 2 * var(--pu-pad)));
  padding: var(--pu-gap-s) var(--pu-pad);
  border-radius: var(--pu-radius-m);
  background: var(--pu-fg);
  color: var(--pu-bg);
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 600;
  text-align: center;
  opacity: 0;
  visibility: hidden;
  transform: translateX(-50%);
  pointer-events: none;
  box-shadow: var(--pu-shadow-2);
}
.pu-toast-shown {
  opacity: 1;
  visibility: visible;
}
@media (prefers-reduced-motion: no-preference) {
  .pu-toast {
    transform: translate(-50%, 8px);
    transition: opacity 200ms ease-out, transform 200ms ease-out, visibility 0s linear 200ms;
  }
  .pu-toast-shown {
    transform: translateX(-50%);
    transition-delay: 0s;
  }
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

/// A short message above the bottom bar that fades by itself. Setting `message` to `Some(text)`
/// shows it for `duration_ms` milliseconds; setting it again restarts the time. The element is
/// always present as a polite live region (`role="status"`), so assistive technology reads each
/// new message. It sits above the bar and the magic button and below the `Dialog` layer.
#[component]
pub fn Toast(
    #[prop(into)] message: Signal<Option<String>>,
    #[prop(default = 2000)] duration_ms: u64,
) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let shown = RwSignal::new(false);
    let ticket = StoredValue::new(0_u64);
    Effect::new(move |_| {
        if let Some(next) = message.get() {
            text.set(next);
            shown.set(true);
            let mine = ticket.get_value() + 1;
            ticket.set_value(mine);
            set_timeout(
                move || {
                    if ticket.try_get_value() == Some(mine) {
                        shown.try_set(false);
                    }
                },
                Duration::from_millis(duration_ms),
            );
        }
    });
    view! {
        <div class="pu-toast" class:pu-toast-shown=move || shown.get() role="status">
            {move || text.get()}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::CSS;

    fn z_index_of(selector: &str) -> u32 {
        CSS.split(selector)
            .nth(1)
            .and_then(|rest| rest.split("z-index:").nth(1))
            .and_then(|rest| rest.split(';').next())
            .and_then(|value| value.trim().parse().ok())
            .expect("a z-index")
    }

    #[test]
    fn toast_sits_below_the_dialog_layer_and_above_the_bar() {
        let toast = z_index_of(".pu-toast {");
        let dialog = z_index_of(".pu-dialog-layer {");
        assert!(
            toast < dialog,
            "toast {toast} must be below dialog {dialog}"
        );
        // The bar is 400 and the magic button 500.
        assert!(toast > 500);
    }

    #[test]
    fn toast_motion_is_inside_the_reduced_motion_guard() {
        let guard = CSS.find("prefers-reduced-motion: no-preference").unwrap();
        assert!(!CSS[..guard].contains("transition"));
    }

    #[test]
    fn toast_does_not_block_taps() {
        assert!(CSS.contains("pointer-events: none"));
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("feedback.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "exercise", "backup"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
