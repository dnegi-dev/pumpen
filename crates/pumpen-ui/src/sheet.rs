//! A bottom sheet: a dialog that comes up from the bottom edge. Generic, no domain words
//! (ADR 0010).
//!
//! Render it only while it is open, for example inside a `Show`. A tap beside it, Escape and the
//! close button call `on_close`. Focus moves into the sheet and returns to where it was when the
//! sheet is gone.

use crate::text::{Button, ButtonVariant, Heading};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-sheet-layer {
  position: fixed;
  inset: 0;
  z-index: 600;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  align-items: center;
  background: var(--pu-scrim);
  touch-action: none;
  overscroll-behavior: contain;
}
.pu-sheet {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  width: 100%;
  max-width: 40rem;
  max-height: 88%;
  border-radius: var(--pu-radius-l) var(--pu-radius-l) 0 0;
  background: var(--pu-bg);
  color: var(--pu-fg);
  box-shadow: var(--pu-shadow-2);
  outline: none;
}
.pu-sheet-header {
  display: flex;
  flex: none;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: var(--pu-gap-s) var(--pu-gap-m);
  padding: var(--pu-pad) calc(var(--pu-pad) + env(safe-area-inset-right)) var(--pu-space-2) calc(var(--pu-pad) + env(safe-area-inset-left));
}
.pu-sheet-header > .pu-button {
  margin-left: auto;
}
.pu-sheet-body {
  box-sizing: border-box;
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  touch-action: pan-y;
  padding: var(--pu-space-2) calc(var(--pu-pad) + env(safe-area-inset-right)) calc(var(--pu-pad) + env(safe-area-inset-bottom, 0px)) calc(var(--pu-pad) + env(safe-area-inset-left));
}
.pu-sheet-footer {
  display: flex;
  flex: none;
  flex-direction: column;
  gap: var(--pu-gap-s);
  max-height: 40%;
  overflow-y: auto;
  touch-action: pan-y;
  padding: var(--pu-space-3) calc(var(--pu-pad) + env(safe-area-inset-right)) calc(var(--pu-space-3) + env(safe-area-inset-bottom, 0px)) calc(var(--pu-pad) + env(safe-area-inset-left));
  box-shadow: 0 -1px 0 var(--pu-border);
}
.pu-sheet-body:has(+ .pu-sheet-footer) {
  padding-bottom: var(--pu-pad);
}
@media (prefers-reduced-motion: no-preference) {
  .pu-sheet-layer {
    animation: pu-sheet-shade 200ms ease-out backwards;
  }
  .pu-sheet {
    animation: pu-sheet-up 240ms ease-out backwards;
  }
  @keyframes pu-sheet-shade {
    from { background: transparent; }
  }
  @keyframes pu-sheet-up {
    from { transform: translateY(100%); }
  }
}
"##;

fn focused_element() -> Option<web_sys::HtmlElement> {
    web_sys::window()?
        .document()?
        .active_element()?
        .dyn_into()
        .ok()
}

/// Whether a `Dialog` lies above the sheet; then Escape is not meant for the sheet.
fn dialog_is_open() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(".pu-dialog-layer").ok().flatten())
        .is_some()
}

/// The sheet: a `title` with a close button, the `children`, which scroll, and an optional
/// `footer` that stays visible below them.
#[component]
pub fn Sheet(
    #[prop(into)] title: String,
    on_close: Callback<()>,
    #[prop(into, default = "Close".to_string())] close_label: String,
    #[prop(optional, into)] footer: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let opener = StoredValue::new_local(focused_element());
    let panel = NodeRef::<leptos::html::Div>::new();
    let focus_panel = move || {
        if let Some(el) = panel.get_untracked() {
            let _ = el.focus();
        }
    };
    Effect::new(move |_| {
        if panel.get().is_some() {
            focus_panel();
        }
    });
    let keys = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" && !dialog_is_open() {
            ev.prevent_default();
            on_close.run(());
        }
    });
    on_cleanup(move || {
        keys.remove();
        opener.try_with_value(|el| {
            if let Some(el) = el {
                let _ = el.focus();
            }
        });
    });
    // A drag that starts inside and ends beside the sheet is not a tap beside it.
    let pressed_beside = StoredValue::new(false);
    let is_beside = |ev: &web_sys::Event| ev.target() == ev.current_target();
    let label = title.clone();
    let footer_view = footer.map(|f| view! { <div class="pu-sheet-footer">{f.run()}</div> });
    view! {
        <div
            class="pu-sheet-layer"
            on:pointerdown=move |ev| pressed_beside.set_value(is_beside(&ev))
            on:click=move |ev| {
                if is_beside(&ev) && pressed_beside.get_value() {
                    on_close.run(());
                }
            }
        >
            <span tabindex="0" on:focus=move |_| focus_panel()></span>
            <div
                class="pu-sheet"
                role="dialog"
                aria-modal="true"
                aria-label=label
                tabindex="-1"
                node_ref=panel
            >
                <div class="pu-sheet-header">
                    <Heading level=2>{title}</Heading>
                    <Button label=close_label variant=ButtonVariant::Tonal on_press=on_close />
                </div>
                <div class="pu-sheet-body">{children()}</div>
                {footer_view}
            </div>
            <span tabindex="0" on:focus=move |_| focus_panel()></span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_most_88_percent_high_and_below_dialogs_above_the_bars() {
        assert!(CSS.contains("max-height: 88%"));
        assert!(CSS.contains("z-index: 600"));
        assert!(CSS.contains("env(safe-area-inset-bottom"));
    }

    #[test]
    fn motion_stays_inside_the_reduced_motion_guard() {
        let guard = CSS.find("prefers-reduced-motion: no-preference").unwrap();
        assert!(!CSS[..guard].contains("animation"));
        assert!(!CSS[..guard].contains("transition"));
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("sheet.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
