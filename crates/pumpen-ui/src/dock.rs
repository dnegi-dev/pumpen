//! A raised panel fixed at the bottom, in reach of the thumb. Generic, no domain words
//! (ADR 0010).
//!
//! The row with the main button is always the last one, so that button stays at the same place
//! whatever else the panel shows: the panel grows upwards. It reports its height as
//! `--pu-bar-reserve`. Content that would make it higher than 60 % of the screen scrolls inside.
//! `Stepper`s placed in it share a row while they fit. When the panel is narrow for the text
//! size (a large UI scale), everything in it gets tighter, so it does not take the screen.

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
  gap: min(var(--pu-space-2), 8px);
  container: pu-dock / inline-size;
  max-height: 60vh;
  max-height: 60dvh;
  padding: var(--pu-dock-pad) calc(var(--pu-dock-pad) + env(safe-area-inset-right)) calc(var(--pu-dock-pad) + env(safe-area-inset-bottom, 0px)) calc(var(--pu-dock-pad) + env(safe-area-inset-left));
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
:root {
  --pu-dock-pad: min(var(--pu-space-3), 12px);
  --pu-dock-base: max(64px, min(4rem, 17vw));
}
/* The panel is narrow for the text size. */
@container pu-dock (max-width: 18rem) {
  .pu-dock-body > .pu-stepper {
    flex: 1 1 0;
  }
  .pu-dock .pu-stepper-button {
    min-height: var(--pu-dock-base);
  }
  .pu-dock .pu-stepper-number {
    font-size: min(1.5rem, 18cqw, 8.5vw);
    line-height: 1.1;
  }
  .pu-dock .pu-stepper-number-long {
    font-size: min(1.125rem, 13cqw);
  }
  .pu-dock .pu-stepper-unit {
    font-size: min(var(--pu-text-caption), 16cqw, 6.5vw);
    line-height: 1.1;
  }
  .pu-dock .pu-timebar {
    flex-wrap: nowrap;
  }
  .pu-dock .pu-timebar-time {
    flex: 1 1 0;
    gap: 8px;
  }
  .pu-dock .pu-timebar-value {
    font-size: min(var(--pu-text-large), 8vw);
    line-height: 1.2;
  }
  .pu-dock .pu-timebar-track {
    min-width: 0;
  }
  .pu-dock .pu-timebar-actions > .pu-button {
    min-height: 56px;
    padding: 0 8px;
    font-size: min(var(--pu-text-caption), 5vw);
  }
  .pu-dock-row {
    flex-wrap: nowrap;
  }
  .pu-dock-side > .pu-button {
    padding: 0 8px;
    font-size: min(var(--pu-text-body), 5.5vw);
  }
  .pu-dock-primary {
    flex: 1 1 0;
  }
  .pu-dock-primary > .pu-button {
    padding: 0 8px;
    font-size: min(var(--pu-text-body), 6.5vw);
    line-height: 1.15;
    min-height: 88px;
  }
  .pu-dock-body > .pu-button {
    min-height: 56px;
  }
  .pu-dock-body > .pu-button {
    padding: 0 8px;
    font-size: min(var(--pu-text-body), 5vw);
  }
}
/* What is above the panel gets smaller with a large text size too, so it stays in sight. */
:root:has(.pu-dock) .pu-page .pu-row > .pu-button {
  min-height: min(var(--pu-touch), 64px);
  padding-inline: min(var(--pu-pad), 16px);
  font-size: min(var(--pu-text-body), 6vw);
}
:root:has(.pu-dock) .pu-page .pu-row > .pu-text-caption {
  font-size: min(var(--pu-text-caption), 4.8vw);
}
:root:has(.pu-dock) .pu-page h1 {
  font-size: min(var(--pu-text-display), 11vw);
}
:root:has(.pu-dock) .pu-avatar-chip .pu-avatar {
  width: min(4rem, 18vw);
  height: min(4rem, 18vw);
  font-size: min(1.5rem, 7vw);
}
:root:has(.pu-dock) .pu-toast {
  max-width: min(28rem, calc(100% - 2 * min(var(--pu-pad), 16px)));
  padding-inline: min(var(--pu-pad), 16px);
  padding-block: min(var(--pu-gap-s), 8px);
  font-size: min(var(--pu-text-caption), 4.3vw);
}
/* With a large text size there is no room above the panel: the toast goes to the top, where it
   covers the way back for a few seconds rather than what was just changed. `--pu-narrow` is huge
   when the screen is narrower than 18rem and negative else. */
:root:has(.pu-dock) .pu-toast {
  --pu-narrow: calc((18rem - 100vw) * 1000);
  bottom: clamp(
    calc(var(--pu-bar-reserve, 0px) + var(--pu-gap-m)),
    var(--pu-narrow),
    calc(100dvh - env(safe-area-inset-top, 0px) - 8px)
  );
  translate: 0 clamp(0px, var(--pu-narrow), 100%);
}
:root:has(.pu-dock) .pu-toast-with-action {
  column-gap: min(var(--pu-gap-m), 16px);
}
:root:has(.pu-dock) .pu-toast-action {
  padding: 0 min(var(--pu-space-3), 12px);
  min-height: 48px;
  min-width: 48px;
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
    fn tighter_only_when_narrow_for_the_text_and_tap_targets_stay() {
        // 390 px at 100 % is about 23 rem, at 130 % about 17 rem.
        assert!(CSS.contains("@container pu-dock (max-width: 18rem)"));
        assert!(CSS.contains("--pu-dock-base: max(64px,"));
        assert!(rule(".pu-toast-action {").contains("min-height: 48px"));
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
