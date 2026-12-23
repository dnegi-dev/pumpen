//! Text, button and list components. Generic, no domain words (ADR 0010).

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-heading {
  margin: 0;
  font-size: var(--pu-text-large);
  line-height: var(--pu-leading-large);
  font-weight: 750;
  letter-spacing: -0.01em;
}
h1.pu-heading {
  overflow-wrap: anywhere;
  font-size: min(var(--pu-text-display), 14vw);
  line-height: var(--pu-leading-display);
  font-weight: 800;
  letter-spacing: -0.02em;
}
.pu-page-title {
  display: flex;
  flex-direction: column;
  gap: var(--pu-space-1);
  min-width: 0;
}
.pu-overline {
  margin: 0;
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--pu-muted);
}
.pu-text {
  margin: 0;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  font-weight: 400;
  font-variant-numeric: tabular-nums;
}
.pu-text-caption {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-text-large {
  font-size: var(--pu-text-large);
  line-height: var(--pu-leading-large);
  font-weight: 600;
}
.pu-text-code {
  font-family: var(--pu-mono);
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}
.pu-button {
  box-sizing: border-box;
  min-height: var(--pu-touch);
  min-width: var(--pu-touch);
  padding: 0 var(--pu-pad);
  border: 0;
  border-radius: var(--pu-radius-m);
  font: inherit;
  font-size: var(--pu-text-body);
  font-weight: 600;
  letter-spacing: 0.005em;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-user-select: none;
  user-select: none;
}
.pu-button-primary {
  background: var(--pu-accent);
  color: var(--pu-accent-fg);
  box-shadow: var(--pu-shadow-1);
}
.pu-button-tonal {
  background: var(--pu-accent-tint);
  color: var(--pu-accent-text);
}
.pu-button-plain {
  background: transparent;
  color: var(--pu-fg);
  box-shadow: inset 0 0 0 2px var(--pu-outline);
}
.pu-button-danger {
  background: var(--pu-danger);
  color: var(--pu-danger-fg);
  box-shadow: var(--pu-shadow-1);
}
.pu-button-large {
  min-height: 3.75rem;
  font-weight: 700;
}
.pu-button:disabled {
  opacity: 0.4;
  cursor: default;
}
.pu-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-s);
}
.pu-list-item {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--pu-gap-s) var(--pu-gap-m);
  min-width: 0;
  padding-right: var(--pu-pad);
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
}
.pu-list-main {
  box-sizing: border-box;
  flex: 1 1 8rem;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  min-width: 0;
  min-height: var(--pu-touch);
  padding: var(--pu-gap-s) var(--pu-pad);
  border: 0;
  background: transparent;
  color: var(--pu-fg);
  font: inherit;
  text-align: left;
  cursor: pointer;
  touch-action: manipulation;
}
.pu-list-title {
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}
.pu-list-subtitle {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
  font-variant-numeric: tabular-nums;
}
.pu-list-trailing {
  flex: 0 1 auto;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: var(--pu-gap-s);
  min-width: 0;
  max-width: 100%;
  margin-left: auto;
}
.pu-list-trailing > .pu-row {
  flex-wrap: wrap;
  justify-content: flex-end;
}
"##;

/// Size and emphasis of a `Text`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextVariant {
    /// The default, large body text.
    #[default]
    Body,
    /// Smaller, muted text for hints and secondary information.
    Caption,
    /// Text as big as a heading, without heading semantics.
    Large,
    /// Monospace text for raw data such as an encoded string. It wraps anywhere.
    Code,
}

impl TextVariant {
    fn class(self) -> &'static str {
        match self {
            TextVariant::Body => "pu-text",
            TextVariant::Caption => "pu-text pu-text-caption",
            TextVariant::Large => "pu-text pu-text-large",
            TextVariant::Code => "pu-text pu-text-code",
        }
    }
}

/// A heading. `level` 1, 2 or 3 gives `h1`, `h2` or `h3`; other values give `h2`.
#[component]
pub fn Heading(#[prop(default = 2)] level: u8, children: Children) -> impl IntoView {
    match level {
        1 => view! { <h1 class="pu-heading">{children()}</h1> }.into_any(),
        3 => view! { <h3 class="pu-heading">{children()}</h3> }.into_any(),
        _ => view! { <h2 class="pu-heading">{children()}</h2> }.into_any(),
    }
}

/// The level-1 heading of a page with an optional small `overline` caption above it (none when
/// it is empty).
#[component]
pub fn PageTitle(
    #[prop(into)] title: String,
    #[prop(into, optional)] overline: Option<String>,
) -> impl IntoView {
    let overline_view = overline
        .filter(|text| !text.is_empty())
        .map(|text| view! { <p class="pu-overline">{text}</p> });
    view! {
        <div class="pu-page-title">
            {overline_view} <Heading level=1>{title}</Heading>
        </div>
    }
}

/// A paragraph of text.
#[component]
pub fn Text(#[prop(optional)] variant: TextVariant, children: Children) -> impl IntoView {
    view! { <p class=variant.class()>{children()}</p> }
}

/// Emphasis of a `Button`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The default: filled with the primary color.
    #[default]
    Primary,
    /// Outlined, for less important actions.
    Plain,
    /// Tinted fill, lower emphasis than `Primary`.
    Tonal,
    /// Filled with the danger color, for actions that destroy data.
    Danger,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            ButtonVariant::Primary => "pu-button pu-button-primary",
            ButtonVariant::Plain => "pu-button pu-button-plain",
            ButtonVariant::Tonal => "pu-button pu-button-tonal",
            ButtonVariant::Danger => "pu-button pu-button-danger",
        }
    }
}

/// A button at least 48 CSS px high, or 60 px and bold with `large`. `on_press` runs on a tap,
/// unless the button is disabled.
#[component]
pub fn Button(
    #[prop(into)] label: String,
    on_press: Callback<()>,
    #[prop(optional)] variant: ButtonVariant,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] large: bool,
    /// A label that changes while the button is shown; it is used in place of `label` and the
    /// button stays the same element.
    #[prop(optional)]
    live: Option<Signal<String>>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=variant.class()
            class:pu-button-large=large
            disabled=move || disabled.get()
            on:click=move |_| on_press.run(())
        >
            {move || live.map_or_else(|| label.clone(), |l| l.get())}
        </button>
    }
}

/// A list of rows.
#[component]
pub fn List(children: Children) -> impl IntoView {
    view! { <ul class="pu-list">{children()}</ul> }
}

/// A tappable row with a title and an optional subtitle. The optional children are shown
/// at the end of the row, outside the tap area, so they may hold their own buttons.
#[component]
pub fn ListItem(
    #[prop(into)] title: String,
    on_press: Callback<()>,
    #[prop(optional, into)] subtitle: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let subtitle_view = subtitle.map(|text| {
        view! { <span class="pu-list-subtitle">{text}</span> }
    });
    let trailing_view = children.map(|children| {
        view! { <div class="pu-list-trailing">{children()}</div> }
    });
    view! {
        <li class="pu-list-item">
            <button
                type="button"
                class="pu-list-main"
                on:click=move |_| on_press.run(())
            >
                <span class="pu-list-title">{title}</span>
                {subtitle_view}
            </button>
            {trailing_view}
        </li>
    }
}

#[cfg(test)]
mod css_tests {
    use super::CSS;

    #[test]
    fn list_row_wraps_its_trailing_buttons_inside_the_row() {
        let item = CSS
            .split(".pu-list-item {")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        assert!(item.contains("flex-wrap: wrap"));
        let trailing = CSS
            .split(".pu-list-trailing {")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        assert!(trailing.contains("flex-wrap: wrap"));
        assert!(trailing.contains("margin-left: auto"));
        assert!(CSS.contains(".pu-list-trailing > .pu-row {"));
    }

    #[test]
    fn large_buttons_are_60_px_high_and_bold() {
        let rule = CSS
            .split(".pu-button-large {")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        assert!(rule.contains("min-height: 3.75rem"));
        assert!(rule.contains("font-weight: 700"));
    }
}
