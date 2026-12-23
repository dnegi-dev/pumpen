//! Card, section and empty state. Generic, no domain words (ADR 0010).
//!
//! A `Card` is a surface that separates content from the page. A `Section` is a heading with
//! the cards under it. An `EmptyState` tells what to do next when a list has nothing to show.

use crate::text::{Button, Heading};
use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-card {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-s);
  min-width: 0;
  padding: var(--pu-pad);
  border-radius: var(--pu-radius-l);
  background: var(--pu-surface);
  color: var(--pu-fg);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
}
.pu-card-title {
  margin: 0;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  font-weight: 700;
}
.pu-card-body {
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-s);
  min-width: 0;
}
.pu-card-press {
  min-height: var(--pu-touch);
  cursor: pointer;
  touch-action: manipulation;
  -webkit-user-select: none;
  user-select: none;
  transition: transform 120ms ease-out, box-shadow 120ms ease-out;
}
.pu-card-press:active {
  transform: scale(0.985);
  background: var(--pu-surface-raised);
  box-shadow: inset 0 0 0 2px var(--pu-accent);
}
.pu-card-press:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: 2px;
}
.pu-title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: var(--pu-gap-s) var(--pu-gap-m);
  min-width: 0;
}
.pu-title-row > .pu-heading {
  flex: 1 1 auto;
  min-width: 0;
  overflow-wrap: anywhere;
}
.pu-split {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: var(--pu-space-1) var(--pu-gap-m);
}
.pu-split-start {
  font-weight: 700;
}
.pu-split-end {
  color: var(--pu-muted);
  font-size: var(--pu-text-caption);
}
.pu-button-row {
  display: flex;
  flex-wrap: wrap;
  gap: var(--pu-gap-s);
}
.pu-button-row > .pu-button {
  flex: 1 1 8rem;
  padding: 0 var(--pu-space-1);
}
.pu-feature {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-s);
  min-width: 0;
  padding: var(--pu-pad);
  border-radius: var(--pu-radius-l);
  background: var(--pu-accent);
  color: var(--pu-accent-fg);
  box-shadow: var(--pu-shadow-2);
  overflow-wrap: anywhere;
}
.pu-feature-quiet {
  background: var(--pu-surface);
  color: var(--pu-fg);
  box-shadow: inset 0 0 0 1px var(--pu-border);
}
.pu-feature p, .pu-feature ul, .pu-feature h2 {
  margin: 0;
  padding: 0;
}
.pu-feature-overline, .pu-feature-foot {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
}
.pu-feature-title {
  font-size: var(--pu-text-large);
  line-height: var(--pu-leading-large);
}
.pu-feature-rows {
  list-style: none;
}
.pu-feature-row {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 0 var(--pu-gap-m);
}
.pu-feature-value {
  margin-left: auto;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.pu-section {
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-s);
  min-width: 0;
}
.pu-section-body {
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-s);
  min-width: 0;
}
.pu-empty {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--pu-gap-s);
  padding: var(--pu-space-6) var(--pu-pad);
  border: 2px dashed var(--pu-border);
  border-radius: var(--pu-radius-l);
  color: var(--pu-fg);
  text-align: center;
}
.pu-empty-text {
  margin: 0;
  max-width: 28rem;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  color: var(--pu-muted);
}
.pu-card-head {
  display: block;
  box-sizing: border-box;
  width: 100%;
  min-height: 48px;
  margin: 0;
  padding: 0;
  border: 0;
  background: none;
  color: inherit;
  font: inherit;
  text-align: left;
  overflow-wrap: anywhere;
  cursor: pointer;
}
.pu-card-head-text {
  display: block;
  color: var(--pu-muted);
}
.pu-empty-action {
  margin-top: var(--pu-gap-s);
}
@media (prefers-reduced-motion: reduce) {
  .pu-card-press {
    transition: none;
  }
  .pu-card-press:active {
    transform: none;
  }
}
"##;

/// A surface with a border and a soft shadow. With a `title`, it shows it above the content.
/// With `on_press`, the whole card is a tappable, focusable button (Enter and Space also work);
/// without it, the card is plain and not focusable.
#[component]
pub fn Card(
    #[prop(into, optional)] title: Option<String>,
    #[prop(optional)] on_press: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let title_view = title.map(|text| view! { <h3 class="pu-card-title">{text}</h3> });
    let body = view! {
        {title_view}
        <div class="pu-card-body">{children()}</div>
    };
    match on_press {
        Some(press) => view! {
            <div
                class="pu-card pu-card-press"
                role="button"
                tabindex="0"
                on:click=move |_| press.run(())
                on:keydown=move |ev| {
                    let key = ev.key();
                    if key == "Enter" || key == " " {
                        ev.prevent_default();
                        press.run(());
                    }
                }
            >
                {body}
            </div>
        }
        .into_any(),
        None => view! { <div class="pu-card">{body}</div> }.into_any(),
    }
}

/// A card with a tappable head and buttons below it: the `title` with a quiet `end` on its
/// line, and a muted `text`; a tap on them runs `on_press`. The `children` are the buttons.
#[component]
pub fn PressCard(
    #[prop(into)] title: String,
    #[prop(into, optional)] end: String,
    #[prop(into, optional)] text: String,
    on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="pu-card">
            <button type="button" class="pu-card-head" on:click=move |_| on_press.run(())>
                <SplitText start=title end=end />
                {(!text.is_empty()).then(|| view! { <span class="pu-card-head-text">{text}</span> })}
            </button>
            <div class="pu-card-body">{children()}</div>
        </div>
    }
}

/// A heading with the cards (or other content) under it.
/// A level-1 heading with something small at the end of its line, which wraps below when there
/// is no room.
#[component]
pub fn TitleRow(#[prop(into)] title: Signal<String>, children: Children) -> impl IntoView {
    view! {
        <div class="pu-title-row">
            <Heading level=1>{move || title.get()}</Heading>
            {children()}
        </div>
    }
}

/// A strong text at the start and a quiet one at the end of a line. An empty one is left out.
#[component]
pub fn SplitText(
    #[prop(into)] start: String,
    #[prop(into, optional)] end: String,
) -> impl IntoView {
    view! {
        <div class="pu-split">
            <span class="pu-split-start">{start}</span>
            {(!end.is_empty()).then(|| view! { <span class="pu-split-end">{end}</span> })}
        </div>
    }
}

/// Buttons side by side that share the width, and wrap when they do not fit.
#[component]
pub fn ButtonRow(children: Children) -> impl IntoView {
    view! { <div class="pu-button-row">{children()}</div> }
}

/// One line of a `FeatureCard`: a text and a value at the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeatureRow {
    pub text: String,
    pub value: String,
}

/// The one card a page leads with, filled with the accent color, or `quiet` as a plain card:
/// an `overline`, a `title`, a few rows and a `foot` line. Empty parts are left out.
#[component]
pub fn FeatureCard(
    #[prop(into, optional)] overline: String,
    #[prop(into)] title: String,
    #[prop(optional)] rows: Vec<FeatureRow>,
    #[prop(into, optional)] foot: String,
    #[prop(optional)] quiet: bool,
) -> impl IntoView {
    let line = |class: &'static str, text: String| {
        (!text.is_empty()).then(|| view! { <p class=class>{text}</p> })
    };
    let rows_view = (!rows.is_empty()).then(|| {
        let items = rows
            .into_iter()
            .map(|row| {
                view! {
                    <li class="pu-feature-row">
                        <span>{row.text}</span>
                        <span class="pu-feature-value">{row.value}</span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="pu-feature-rows">{items}</ul> }
    });
    view! {
        <div class="pu-feature" class:pu-feature-quiet=quiet>
            {line("pu-feature-overline", overline)}
            <h2 class="pu-feature-title">{title}</h2>
            {rows_view}
            {line("pu-feature-foot", foot)}
        </div>
    }
}

#[component]
pub fn Section(#[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <section class="pu-section">
            <Heading level=2>{title}</Heading>
            <div class="pu-section-body">{children()}</div>
        </section>
    }
}

/// Shown instead of an empty list: a short `title`, a sentence of `text` and, when both
/// `action_label` and `on_action` are given, a button at least 48 px high.
#[component]
pub fn EmptyState(
    #[prop(into)] title: String,
    #[prop(into)] text: String,
    #[prop(into, optional)] action_label: Option<String>,
    #[prop(optional)] on_action: Option<Callback<()>>,
) -> impl IntoView {
    let action = action_label.zip(on_action).map(|(label, press)| {
        view! {
            <div class="pu-empty-action">
                <Button label=label on_press=press />
            </div>
        }
    });
    view! {
        <div class="pu-empty">
            <Heading level=3>{title}</Heading>
            <p class="pu-empty-text">{text}</p>
            {action}
        </div>
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn css_uses_tokens_only() {
        assert!(!super::CSS.contains('#'), "hard-coded color");
        assert!(!super::CSS.contains("rgb"), "hard-coded color");
        assert!(super::CSS.contains(".pu-card-press"));
    }
}
