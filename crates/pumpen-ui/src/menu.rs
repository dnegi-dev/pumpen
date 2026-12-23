//! Menu group, menu row and disclosure. Generic, no domain words (ADR 0010).
//!
//! A `MenuGroup` is an inset surface that holds `MenuRow`s separated by hairlines. A `MenuRow` is
//! one button: icon, title, a muted summary value and a chevron. A `Disclosure` folds a block of
//! content away behind a labelled header.

use crate::icon::{Icon, IconName, IconSize};
use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-menu-group {
  display: flex;
  flex-direction: column;
  gap: var(--pu-space-1);
  min-width: 0;
}
.pu-menu-header {
  margin: 0;
  padding: 0 var(--pu-space-3);
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--pu-muted);
}
.pu-menu-footer {
  margin: 0;
  padding: 0 var(--pu-space-3);
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-menu-rows {
  display: flex;
  flex-direction: column;
  min-width: 0;
  overflow: hidden;
  border-radius: var(--pu-radius-l);
  background: var(--pu-surface);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
}
.pu-menu-rows > .pu-menu-row + .pu-menu-row {
  box-shadow: inset 0 1px 0 var(--pu-border);
}
.pu-menu-rows > .pu-menu-split + .pu-menu-split {
  box-shadow: inset 0 1px 0 var(--pu-border);
}
.pu-menu-split {
  display: flex;
  align-items: stretch;
  min-width: 0;
}
.pu-menu-split > .pu-menu-row {
  flex: 1 1 auto;
  width: auto;
}
.pu-menu-side {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  justify-content: center;
  flex: 0 0 auto;
  min-width: 3.5rem;
  border: 0;
  border-left: 1px solid var(--pu-border);
  background: transparent;
  color: var(--pu-danger);
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-menu-side:active {
  background: var(--pu-accent-tint);
}
.pu-menu-side:focus-visible {
  outline: 3px solid var(--pu-outline);
  outline-offset: -3px;
}
.pu-menu-row {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: min(var(--pu-gap-m), 3vw);
  width: 100%;
  min-width: 0;
  min-height: 3.5rem;
  padding: var(--pu-space-2) min(var(--pu-pad), 4vw);
  border: 0;
  background: transparent;
  color: var(--pu-fg);
  font: inherit;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  text-align: left;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-user-select: none;
  user-select: none;
  -webkit-tap-highlight-color: transparent;
}
.pu-menu-row:active {
  background: var(--pu-accent-tint);
}
.pu-menu-row:focus-visible {
  outline: 3px solid var(--pu-outline);
  outline-offset: -3px;
}
.pu-menu-row .pu-icon {
  color: var(--pu-accent-text);
}
.pu-menu-title {
  flex: 1 1 auto;
  min-width: 0;
  overflow-wrap: anywhere;
  font-weight: 600;
}
.pu-menu-value {
  flex: 0 1 auto;
  min-width: 0;
  max-width: 100%;
  overflow-wrap: anywhere;
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-menu-chevron {
  color: var(--pu-muted);
}
.pu-menu-lines {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  min-width: 0;
}
.pu-menu-detail {
  display: flex;
  flex-wrap: wrap;
  column-gap: var(--pu-gap-s);
  min-width: 0;
  overflow-wrap: anywhere;
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-menu-reward {
  color: var(--pu-reward);
  font-weight: 600;
}
.pu-menu-text {
  display: flex;
  flex: 1 1 auto;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  column-gap: var(--pu-gap-s);
  min-width: 0;
}
.pu-menu-row-danger,
.pu-menu-row-danger .pu-icon {
  color: var(--pu-danger);
}
.pu-menu-row-reward .pu-menu-title {
  color: var(--pu-reward);
}
.pu-disclosure {
  display: flex;
  flex-direction: column;
  min-width: 0;
}
.pu-disclosure-header {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: var(--pu-gap-m);
  width: 100%;
  min-height: var(--pu-touch);
  padding: var(--pu-space-2) var(--pu-space-3);
  border: 0;
  border-radius: var(--pu-radius-m);
  background: transparent;
  color: var(--pu-fg);
  font: inherit;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  font-weight: 600;
  text-align: left;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-disclosure-header:active {
  background: var(--pu-accent-tint);
}
.pu-disclosure-header:focus-visible {
  outline: 3px solid var(--pu-outline);
  outline-offset: -3px;
}
.pu-disclosure-label {
  flex: 1 1 auto;
  min-width: 0;
}
.pu-disclosure-chevron {
  display: inline-flex;
  color: var(--pu-muted);
}
.pu-disclosure-open .pu-disclosure-chevron {
  transform: rotate(90deg);
}
.pu-disclosure-content {
  padding: var(--pu-space-2) var(--pu-space-3) var(--pu-space-3);
}
@media (prefers-reduced-motion: no-preference) {
  .pu-menu-row {
    transition: background-color 120ms ease-out;
  }
  .pu-menu-chevron {
    transition: transform 120ms ease-out;
  }
  .pu-menu-row:active .pu-menu-chevron {
    transform: translateX(2px);
  }
  .pu-disclosure-header {
    transition: background-color 120ms ease-out;
  }
  .pu-disclosure-chevron {
    transition: transform 160ms ease-out;
  }
  @keyframes pu-disclosure-reveal {
    from { opacity: 0; transform: translateY(-6px); }
    to { opacity: 1; transform: none; }
  }
  .pu-disclosure-content {
    animation: pu-disclosure-reveal 160ms ease-out backwards;
  }
}
"##;

/// A group of `MenuRow`s on one rounded surface, with an optional `header` above and `footer`
/// below it.
#[component]
pub fn MenuGroup(
    #[prop(into, optional)] header: Option<String>,
    #[prop(into, optional)] footer: Option<String>,
    children: Children,
) -> impl IntoView {
    let header_view = header.map(|text| view! { <h2 class="pu-menu-header">{text}</h2> });
    let footer_view = footer.map(|text| view! { <p class="pu-menu-footer">{text}</p> });
    view! {
        <div class="pu-menu-group">
            {header_view} <div class="pu-menu-rows" role="group">
                {children()}
            </div> {footer_view}
        </div>
    }
}

/// How a `MenuRow` looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RowTone {
    /// The default: normal text.
    #[default]
    Normal,
    /// Red text, for an action that destroys data. It has no chevron.
    Danger,
    /// The reward color, for something that was achieved.
    Reward,
}

impl RowTone {
    fn class(self) -> &'static str {
        match self {
            RowTone::Normal => "pu-menu-row",
            RowTone::Danger => "pu-menu-row pu-menu-row-danger",
            RowTone::Reward => "pu-menu-row pu-menu-row-reward",
        }
    }

    /// Whether a row of this tone shows its chevron, given the `chevron` prop.
    fn shows_chevron(self, chevron: bool) -> bool {
        chevron && self != RowTone::Danger
    }
}

/// One tappable row of a `MenuGroup`: the whole row is a single button at least 56 px high with
/// an optional icon (or a `leading` view such as a round picture), the `title`, a muted `value`
/// and a chevron. The value goes below the title when both do not fit side by side, and nothing
/// is cut off. `detail` and `reward` make a second line under them, `reward` in the reward color.
/// With tone `Danger` the row is red and has no chevron; `chevron=false` also hides it.
#[component]
pub fn MenuRow(
    #[prop(into)] title: String,
    on_press: Callback<()>,
    #[prop(optional, into)] value: Option<Signal<String>>,
    #[prop(optional)] icon: Option<IconName>,
    #[prop(optional)] leading: Option<ViewFn>,
    #[prop(optional)] tone: RowTone,
    #[prop(default = true)] chevron: bool,
    /// Every row wraps; kept so that callers need no change.
    #[prop(optional)]
    wrap: bool,
    #[prop(into, optional)] detail: String,
    #[prop(into, optional)] reward: String,
) -> impl IntoView {
    let _ = wrap;
    let leading_view = leading.map(|view| view.run());
    let icon_view = icon.map(|name| view! { <Icon name=name size=IconSize::Small /> });
    let value_view = value.map(|value| {
        view! { <span class="pu-menu-value">{move || value.get()}</span> }
    });
    let chevron_view = tone.shows_chevron(chevron).then(|| {
        view! {
            <span class="pu-menu-chevron">
                <Icon name=IconName::ChevronRight size=IconSize::Small />
            </span>
        }
    });
    let detail_view = (!detail.is_empty() || !reward.is_empty()).then(|| {
        view! {
            <span class="pu-menu-detail">
                {(!detail.is_empty()).then(|| view! { <span>{detail}</span> })}
                {(!reward.is_empty())
                    .then(|| view! { <span class="pu-menu-reward">{reward}</span> })}
            </span>
        }
    });
    view! {
        <button type="button" class=tone.class() on:click=move |_| on_press.run(())>
            {icon_view} {leading_view} <span class="pu-menu-lines">
                <span class="pu-menu-text">
                    <span class="pu-menu-title">{title}</span>
                    {value_view}
                </span>
                {detail_view}
            </span> {chevron_view}
        </button>
    }
}

/// A `MenuRow` with a second, separate icon button at its right edge (for example to remove the
/// row). Tapping the row runs `on_press`; only the icon button runs `on_side`. `side_label` is
/// the accessible name of the icon button.
#[component]
pub fn SplitMenuRow(
    #[prop(into)] title: String,
    on_press: Callback<()>,
    on_side: Callback<()>,
    side_icon: IconName,
    #[prop(into)] side_label: String,
    value: Signal<String>,
    icon: IconName,
) -> impl IntoView {
    view! {
        <div class="pu-menu-split">
            <MenuRow
                title=title
                on_press=on_press
                value=value
                icon=icon
                chevron=false
            />
            <button
                type="button"
                class="pu-menu-side"
                aria-label=side_label
                on:click=move |_| on_side.run(())
            >
                <Icon name=side_icon size=IconSize::Small />
            </button>
        </div>
    }
}

/// The `aria-expanded` value for a disclosure state.
fn aria_expanded(open: bool) -> &'static str {
    if open { "true" } else { "false" }
}

/// A header row that folds its children away. The content is mounted only while `open` is
/// `true`; the header toggles it and sets `aria-expanded`.
#[component]
pub fn Disclosure(
    #[prop(into)] label: String,
    open: RwSignal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <div class="pu-disclosure" class:pu-disclosure-open=move || open.get()>
            <button
                type="button"
                class="pu-disclosure-header"
                aria-expanded=move || aria_expanded(open.get())
                on:click=move |_| open.update(|state| *state = !*state)
            >
                <span class="pu-disclosure-label">{label}</span>
                <span class="pu-disclosure-chevron">
                    <Icon name=IconName::ChevronRight size=IconSize::Small />
                </span>
            </button>
            <Show when=move || open.get()>
                <div class="pu-disclosure-content">{children()}</div>
            </Show>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_at_least_48_px_high() {
        // 3.5rem is 56 px; the design asks for 48 px at least.
        assert!(CSS.contains("min-height: 3.5rem"));
        assert!(CSS.contains(".pu-menu-row {"));
    }

    #[test]
    fn danger_rows_have_no_chevron() {
        assert!(RowTone::Normal.shows_chevron(true));
        assert!(!RowTone::Normal.shows_chevron(false));
        assert!(!RowTone::Danger.shows_chevron(true));
        assert!(RowTone::Danger.class().contains("pu-menu-row-danger"));
    }

    #[test]
    fn value_wraps_and_is_never_cut() {
        assert!(!CSS.contains("text-overflow"));
        assert!(!CSS.contains("white-space: nowrap"));
        assert!(CSS.contains(".pu-menu-text"));
    }

    #[test]
    fn disclosure_state_maps_to_aria_expanded() {
        assert_eq!(aria_expanded(true), "true");
        assert_eq!(aria_expanded(false), "false");
    }

    #[test]
    fn motion_stays_inside_the_reduced_motion_guard() {
        let guard = CSS.find("prefers-reduced-motion: no-preference").unwrap();
        assert!(!CSS[..guard].contains("transition"));
        assert!(!CSS[..guard].contains("animation"));
        assert!(!CSS[..guard].contains("@keyframes"));
    }

    #[test]
    fn css_uses_tokens_only() {
        assert!(!CSS.contains('#'), "hard-coded color");
        assert!(!CSS.contains("rgb"), "hard-coded color");
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("menu.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in [
            "workout", "machine", "plan", "gym", "person", "exercise", "backup", "weights",
        ] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
