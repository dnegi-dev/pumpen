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

/// A heading with the cards (or other content) under it.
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
