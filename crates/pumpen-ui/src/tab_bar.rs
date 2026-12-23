//! A fixed bar at the bottom with 3 to 5 tabs, each an icon above a label. Generic, no domain
//! words (ADR 0010).
//!
//! It keeps clear of the home indicator and reports its height as `--pu-bar-reserve`, as
//! `BottomBar` does. Tabs that do not fit side by side wrap to a second row, so no label is cut.

use crate::bottom_bar::reserve_height;
use crate::icon::{Icon, IconName, IconSize};
use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-tabbar {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 400;
  box-sizing: border-box;
  display: flex;
  flex-wrap: wrap;
  padding: var(--pu-space-1) env(safe-area-inset-right) calc(var(--pu-space-1) + env(safe-area-inset-bottom, 0px)) env(safe-area-inset-left);
  background: var(--pu-surface);
  box-shadow: 0 -1px 0 var(--pu-border);
}
.pu-tab {
  box-sizing: border-box;
  flex: 1 1 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.125rem;
  min-width: max-content;
  min-height: max(48px, 3.25rem);
  padding: var(--pu-space-1) 0.25rem;
  border: 0;
  border-radius: var(--pu-radius-m);
  background: transparent;
  color: var(--pu-muted);
  font: inherit;
  font-size: 0.8125rem;
  font-weight: 500;
  line-height: var(--pu-leading-caption);
  white-space: nowrap;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-user-select: none;
  user-select: none;
  -webkit-tap-highlight-color: transparent;
}
.pu-tab-current {
  color: var(--pu-accent-text);
  font-weight: 800;
}
.pu-tab:active {
  background: var(--pu-accent-tint);
}
.pu-tab:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: -3px;
}
"##;

/// One tab of a `TabBar`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tab {
    pub label: String,
    pub icon: IconName,
}

impl Tab {
    pub fn new(label: impl Into<String>, icon: IconName) -> Self {
        Self {
            label: label.into(),
            icon,
        }
    }
}

/// The bar. `current` is the index of the marked tab; `on_select` gets the index of a tapped one.
#[component]
pub fn TabBar(
    tabs: Vec<Tab>,
    #[prop(into)] current: Signal<usize>,
    on_select: Callback<usize>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Nav>::new();
    reserve_height(node);
    let items = tabs
        .into_iter()
        .enumerate()
        .map(|(i, tab)| {
            let is_current = move || current.get() == i;
            view! {
                <button
                    type="button"
                    class="pu-tab"
                    class:pu-tab-current=is_current
                    aria-current=move || is_current().then_some("page")
                    on:click=move |_| on_select.run(i)
                >
                    <Icon name=tab.icon size=IconSize::Medium />
                    <span>{tab.label}</span>
                </button>
            }
        })
        .collect_view();
    view! {
        <nav class="pu-tabbar" node_ref=node>
            {items}
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_are_48_px_high_readable_and_clear_of_the_home_indicator() {
        assert!(CSS.contains("min-height: max(48px"));
        assert!(CSS.contains("font-size: 0.8125rem"));
        assert!(CSS.contains("env(safe-area-inset-bottom"));
        assert!(CSS.contains("flex-wrap: wrap"));
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("tab_bar.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
