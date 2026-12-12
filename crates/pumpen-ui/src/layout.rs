//! Layout components: page, stack, row, spacer, tint and image. Generic, no domain words (ADR 0010).
//!
//! This module also owns the one `:root` block of colors and sizes that every component reads.

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
:root {
  --pu-bg: #14161c;
  --pu-surface: #222631;
  --pu-fg: #f4f5f7;
  --pu-muted: #a9aebb;
  --pu-primary: #3366ff;
  --pu-primary-fg: #ffffff;
  --pu-touch: 48px;
  --pu-pad: 16px;
  --pu-gap-s: 8px;
  --pu-gap-m: 16px;
  --pu-gap-l: 24px;
  --pu-radius: 14px;
  --pu-text: 1.25rem;
  --pu-text-caption: 1rem;
  --pu-text-large: 1.75rem;
  --pu-ease: 400ms ease-in-out;
}
html, body {
  margin: 0;
  overscroll-behavior: none;
  background: var(--pu-bg);
  color: var(--pu-fg);
  font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
}
.pu-page {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  min-height: 100vh;
  min-height: 100dvh;
  padding-top: calc(var(--pu-pad) + env(safe-area-inset-top));
  padding-right: calc(var(--pu-pad) + env(safe-area-inset-right));
  padding-bottom: calc(var(--pu-pad) + env(safe-area-inset-bottom));
  padding-left: calc(var(--pu-pad) + env(safe-area-inset-left));
  overflow: hidden;
  overscroll-behavior: none;
}
.pu-page-scroll {
  overflow-y: auto;
}
.pu-stack, .pu-row {
  display: flex;
  min-width: 0;
}
.pu-stack {
  flex-direction: column;
}
.pu-row {
  flex-direction: row;
}
.pu-gap-zero { gap: 0; }
.pu-gap-small { gap: var(--pu-gap-s); }
.pu-gap-medium { gap: var(--pu-gap-m); }
.pu-gap-large { gap: var(--pu-gap-l); }
.pu-align-start { align-items: flex-start; }
.pu-align-center { align-items: center; }
.pu-align-end { align-items: flex-end; }
.pu-align-stretch { align-items: stretch; }
.pu-justify-start { justify-content: flex-start; }
.pu-justify-center { justify-content: center; }
.pu-justify-end { justify-content: flex-end; }
.pu-justify-between { justify-content: space-between; }
.pu-justify-around { justify-content: space-around; }
.pu-spacer {
  flex: 1 1 auto;
  min-width: 0.5rem;
  min-height: 0.5rem;
}
.pu-tint {
  box-sizing: border-box;
  min-height: 100vh;
  min-height: 100dvh;
  transition: background-color var(--pu-ease);
}
.pu-image {
  display: block;
  flex: none;
  object-fit: cover;
}
.pu-image-round {
  border-radius: 50%;
}
"##;

/// Space between the children of a `Stack` or `Row`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gap {
    /// No space.
    Zero,
    /// 8 px.
    Small,
    /// 16 px, the default.
    #[default]
    Medium,
    /// 24 px.
    Large,
}

impl Gap {
    fn class(self) -> &'static str {
        match self {
            Gap::Zero => "pu-gap-zero",
            Gap::Small => "pu-gap-small",
            Gap::Medium => "pu-gap-medium",
            Gap::Large => "pu-gap-large",
        }
    }
}

/// Position of the children across the cross axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    /// The default.
    #[default]
    Stretch,
}

impl Align {
    fn class(self) -> &'static str {
        match self {
            Align::Start => "pu-align-start",
            Align::Center => "pu-align-center",
            Align::End => "pu-align-end",
            Align::Stretch => "pu-align-stretch",
        }
    }
}

/// Position of the children along the main axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    /// The default.
    #[default]
    Start,
    Center,
    End,
    Between,
    Around,
}

impl Justify {
    fn class(self) -> &'static str {
        match self {
            Justify::Start => "pu-justify-start",
            Justify::Center => "pu-justify-center",
            Justify::End => "pu-justify-end",
            Justify::Between => "pu-justify-between",
            Justify::Around => "pu-justify-around",
        }
    }
}

/// The full-screen container of a screen. It keeps its content inside the safe areas
/// (`env(safe-area-inset-*)`) and never rubber-bands. Pass `scroll` only where the page may scroll.
#[component]
pub fn Page(#[prop(optional)] scroll: bool, children: Children) -> impl IntoView {
    view! {
        <div class="pu-page" class:pu-page-scroll=scroll>
            {children()}
        </div>
    }
}

/// Children in a column.
#[component]
pub fn Stack(
    #[prop(optional)] gap: Gap,
    #[prop(optional)] align: Align,
    #[prop(optional)] justify: Justify,
    children: Children,
) -> impl IntoView {
    let class = format!(
        "pu-stack {} {} {}",
        gap.class(),
        align.class(),
        justify.class()
    );
    view! { <div class=class>{children()}</div> }
}

/// Children in a row.
#[component]
pub fn Row(
    #[prop(optional)] gap: Gap,
    #[prop(optional)] align: Align,
    #[prop(optional)] justify: Justify,
    children: Children,
) -> impl IntoView {
    let class = format!(
        "pu-row {} {} {}",
        gap.class(),
        align.class(),
        justify.class()
    );
    view! { <div class=class>{children()}</div> }
}

/// Takes up all free space in a `Stack` or `Row`, pushing the rest apart.
#[component]
pub fn Spacer() -> impl IntoView {
    view! { <div class="pu-spacer" aria-hidden="true"></div> }
}

/// Fills the screen with a background color. A change of `color` fades smoothly.
#[component]
pub fn Tint(#[prop(into)] color: Signal<String>, children: Children) -> impl IntoView {
    view! {
        <div class="pu-tint" style:background-color=move || color.get()>
            {children()}
        </div>
    }
}

/// An image that is `size` CSS px square. With `round`, it is a circle.
#[component]
pub fn Image(
    #[prop(into)] src: String,
    #[prop(into)] alt: String,
    #[prop(default = 96)] size: u32,
    #[prop(optional)] round: bool,
) -> impl IntoView {
    let side = format!("width: {size}px; height: {size}px;");
    view! {
        <img
            class="pu-image"
            class:pu-image-round=round
            src=src
            alt=alt
            style=side
        />
    }
}
