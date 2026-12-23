//! A raised panel fixed at the bottom, in reach of the thumb. Generic, no domain words
//! (ADR 0010).
//!
//! The row with the main button is always the last one, so that button stays at the same place
//! whatever else the panel shows: the panel grows upwards. It reports its height as
//! `--pu-bar-reserve`. Content that would make it higher than 60 % of the screen scrolls inside.
//! `Stepper`s placed in it share a row while they fit.

use crate::bottom_bar::reserve_height;
use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-dock {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 400;
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  gap: var(--pu-space-2);
  max-height: 60vh;
  max-height: 60dvh;
  padding: var(--pu-space-3) calc(var(--pu-space-3) + env(safe-area-inset-right)) calc(var(--pu-space-3) + env(safe-area-inset-bottom, 0px)) calc(var(--pu-space-3) + env(safe-area-inset-left));
  border-radius: var(--pu-radius-l) var(--pu-radius-l) 0 0;
  background: var(--pu-surface);
  color: var(--pu-fg);
  box-shadow: 0 -1px 0 var(--pu-border), 0 -6px 18px var(--pu-shadow-color);
}
.pu-dock-body {
  display: flex;
  flex: 0 1 auto;
  flex-wrap: wrap;
  gap: var(--pu-space-2);
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
}
.pu-dock-body > * {
  flex: 1 1 100%;
  min-width: 0;
}
.pu-dock-body > .pu-stepper {
  flex: 1 1 10.5rem;
}
.pu-dock-row {
  display: flex;
  flex: none;
  flex-wrap: wrap;
  align-items: stretch;
  gap: var(--pu-space-2);
}
.pu-dock-side {
  display: flex;
  flex: 0 1 auto;
  min-width: 0;
}
.pu-dock-side:empty {
  display: none;
}
.pu-dock-primary {
  display: flex;
  flex: 1 1 10rem;
  min-width: 0;
}
.pu-dock-primary > * {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
  min-height: max(60px, 3.75rem);
}
/* A floating round button stays above the panel, and the page and toasts stay above it. */
:root:has(.pu-dock) .pu-magic {
  bottom: calc(var(--pu-bar-reserve, 0px) + var(--pu-space-1));
}
:root:has(.pu-dock):has(.pu-magic) .pu-page {
  padding-bottom: calc(var(--pu-pad) + var(--pu-bar-reserve) + 5.75rem);
}
:root:has(.pu-dock):has(.pu-magic) .pu-toast {
  bottom: calc(var(--pu-bar-reserve, 0px) + 5.75rem);
}
"##;

/// The panel. From top to bottom: `top`, the `children`, then one row with `side`, a small
/// button, and `primary`, one large button that takes the rest. Without `primary` and `side`
/// there is no button row. `top` and `side` may render nothing for a while.
#[component]
pub fn Dock(
    #[prop(optional, into)] top: Option<ViewFn>,
    #[prop(optional, into)] side: Option<ViewFn>,
    #[prop(optional, into)] primary: Option<ViewFn>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Div>::new();
    reserve_height(node);
    let row = (side.is_some() || primary.is_some()).then(|| {
        view! {
            <div class="pu-dock-row">
                <div class="pu-dock-side">{side.map(|v| v.run())}</div>
                <div class="pu-dock-primary">{primary.map(|v| v.run())}</div>
            </div>
        }
    });
    view! {
        <div class="pu-dock" node_ref=node>
            <div class="pu-dock-body">{top.map(|v| v.run())} {children.map(|c| c())}</div>
            {row}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(selector: &str) -> &'static str {
        CSS.split(selector)
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap()
    }

    #[test]
    fn at_most_60_percent_high_with_a_body_that_scrolls_and_a_row_that_stays() {
        assert!(rule(".pu-dock {").contains("max-height: 60dvh"));
        assert!(rule(".pu-dock-body {").contains("overflow-y: auto"));
        assert!(rule(".pu-dock-row {").contains("flex: none"));
        assert!(CSS.contains("env(safe-area-inset-bottom"));
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("dock.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
