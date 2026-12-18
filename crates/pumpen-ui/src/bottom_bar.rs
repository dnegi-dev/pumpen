//! A fixed bar at the bottom of the screen with a Back and a Next button and, optionally, a
//! middle button. Generic, no domain
//! words (ADR 0010). Both react to a plain tap (ADR 0012).
//!
//! The bar keeps clear of the home indicator with `env(safe-area-inset-bottom)` and sits below
//! the `Dialog` layer. `Page` reserves its height through `--pu-bar-reserve` while a bar is shown.

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-bar {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 400;
  box-sizing: border-box;
  display: flex;
  flex-direction: row;
  gap: var(--pu-gap-m);
  padding: var(--pu-space-3) calc(var(--pu-pad) + env(safe-area-inset-right)) calc(var(--pu-space-3) + env(safe-area-inset-bottom, 0px)) calc(var(--pu-pad) + env(safe-area-inset-left));
  background: var(--pu-surface);
  box-shadow: 0 -1px 0 var(--pu-border);
}
.pu-bar-slot {
  flex: 1 1 0;
  min-width: 0;
  display: flex;
}
.pu-bar-button {
  flex: 1 1 auto;
  min-height: 3.5rem;
  width: 100%;
}
"##;

/// One button of a `BottomBar`.
#[derive(Clone)]
pub struct BarAction {
    pub label: String,
    pub enabled: Signal<bool>,
    pub on_press: Callback<()>,
}

impl BarAction {
    /// An enabled action with a label and a tap handler.
    pub fn new(label: impl Into<String>, on_press: Callback<()>) -> Self {
        Self {
            label: label.into(),
            enabled: Signal::stored(true),
            on_press,
        }
    }

    /// The same action, enabled only while `enabled` is true.
    pub fn enabled(mut self, enabled: impl Into<Signal<bool>>) -> Self {
        self.enabled = enabled.into();
        self
    }
}

fn slot(action: Option<BarAction>, class: &'static str) -> impl IntoView {
    action.map(|action| {
        let enabled = action.enabled;
        let on_press = action.on_press;
        view! {
            <button
                type="button"
                class=class
                disabled=move || !enabled.get()
                on:click=move |_| on_press.run(())
            >
                {action.label}
            </button>
        }
    })
}

/// The bar. A hidden side (`None`) leaves its half empty. The optional `middle` button sits
/// between the two and is left out while it is `None`, so a bar without it keeps two buttons.
#[component]
pub fn BottomBar(
    #[prop(into)] back: Signal<Option<BarAction>>,
    #[prop(optional, into)] middle: Signal<Option<BarAction>>,
    #[prop(into)] next: Signal<Option<BarAction>>,
) -> impl IntoView {
    view! {
        <nav class="pu-bar">
            <div class="pu-bar-slot">
                {move || slot(back.get(), "pu-button pu-button-plain pu-bar-button")}
            </div>
            {move || {
                middle
                    .get()
                    .map(|action| {
                        view! {
                            <div class="pu-bar-slot">
                                {slot(Some(action), "pu-button pu-button-primary pu-bar-button")}
                            </div>
                        }
                    })
            }}
            <div class="pu-bar-slot">
                {move || slot(next.get(), "pu-button pu-button-primary pu-bar-button")}
            </div>
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_keeps_clear_of_the_home_indicator_and_below_dialogs() {
        assert!(CSS.contains("env(safe-area-inset-bottom"));
        assert!(CSS.contains("min-height: 3.5rem"));
        let z: u32 = CSS
            .split("z-index:")
            .nth(1)
            .and_then(|s| s.split(';').next())
            .and_then(|s| s.trim().parse().ok())
            .expect("a z-index");
        assert!(z < 1000, "the dialog layer is 1000");
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("bottom_bar.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
