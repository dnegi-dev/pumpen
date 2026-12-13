//! Layout components: page, stack, row, spacer, tint and image. Generic, no domain words (ADR 0010).
//!
//! This module also owns the one `:root` block of colors and sizes that every component reads.

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
:root {
  color-scheme: dark;
  --pu-bg: #0f1115;
  --pu-surface: #1a1d24;
  --pu-surface-raised: #242833;
  --pu-border: #2d323e;
  --pu-outline: #6b7384;
  --pu-fg: #f2f4f8;
  --pu-muted: #a4abb8;
  --pu-accent: #3566f0;
  --pu-accent-fg: #ffffff;
  --pu-accent-text: #8fb0ff;
  --pu-accent-tint: rgba(53, 102, 240, 0.24);
  --pu-danger: #ff6b6b;
  --pu-danger-fg: #1c0606;
  --pu-track: #3a4050;
  --pu-knob: #ffffff;
  --pu-on-color: #ffffff;
  --pu-scrim: rgba(0, 0, 0, 0.6);
  --pu-shadow-color: rgba(0, 0, 0, 0.45);
  --pu-shadow-1: 0 1px 2px var(--pu-shadow-color);
  --pu-shadow-2: 0 6px 18px var(--pu-shadow-color);
  --pu-primary: var(--pu-accent);
  --pu-primary-fg: var(--pu-accent-fg);
  --pu-touch: 48px;
  --pu-pad: 16px;
  --pu-space-1: 4px;
  --pu-space-2: 8px;
  --pu-space-3: 12px;
  --pu-space-4: 16px;
  --pu-space-5: 24px;
  --pu-space-6: 32px;
  --pu-gap-s: var(--pu-space-2);
  --pu-gap-m: var(--pu-space-4);
  --pu-gap-l: var(--pu-space-5);
  --pu-radius-s: 8px;
  --pu-radius-m: 14px;
  --pu-radius-l: 22px;
  --pu-radius: var(--pu-radius-m);
  --pu-font: "Helvetica Neue", Helvetica, Arial, "Liberation Sans", "Nimbus Sans", sans-serif;
  --pu-mono: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  --pu-text-caption: 1rem;
  --pu-text-body: 1.25rem;
  --pu-text-large: 1.75rem;
  --pu-text-display: 2.25rem;
  --pu-text: var(--pu-text-body);
  --pu-leading-caption: 1.3;
  --pu-leading-body: 1.4;
  --pu-leading-large: 1.2;
  --pu-leading-display: 1.1;
  --pu-magic-reserve: calc(152px + env(safe-area-inset-bottom, 0px));
  --pu-bar-reserve: calc(56px + 2 * var(--pu-space-3) + env(safe-area-inset-bottom, 0px));
  --pu-bottom-reserve: var(--pu-magic-reserve);
  --pu-ease: 400ms ease-in-out;
}
@media (prefers-color-scheme: light) {
  :root {
    color-scheme: light;
    --pu-bg: #f4f6fa;
    --pu-surface: #ffffff;
    --pu-surface-raised: #ffffff;
    --pu-border: #dce0e8;
    --pu-outline: #7a8294;
    --pu-fg: #14161c;
    --pu-muted: #566073;
    --pu-accent: #2150e0;
    --pu-accent-fg: #ffffff;
    --pu-accent-text: #1a44c4;
    --pu-accent-tint: rgba(33, 80, 224, 0.12);
    --pu-danger: #c62828;
    --pu-danger-fg: #ffffff;
    --pu-track: #b9c0cd;
    --pu-scrim: rgba(20, 22, 28, 0.45);
    --pu-shadow-color: rgba(20, 30, 60, 0.16);
  }
}
html, body {
  margin: 0;
  overscroll-behavior: none;
  background: var(--pu-bg);
  color: var(--pu-fg);
  font-family: var(--pu-font);
  -webkit-text-size-adjust: 100%;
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
  padding-bottom: calc(var(--pu-pad) + var(--pu-bottom-reserve));
}
:root:has(.pu-bar) {
  --pu-bottom-reserve: var(--pu-bar-reserve);
}
:root:has(.pu-bar) .pu-page {
  padding-bottom: calc(var(--pu-pad) + var(--pu-bar-reserve));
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

#[cfg(test)]
mod tests {
    /// Removes `:root { ... }` blocks, also the ones nested in an `@media` rule.
    fn without_root_blocks(css: &str) -> String {
        let mut out = String::new();
        let mut rest = css;
        while let Some(start) = rest.find(":root {") {
            out.push_str(&rest[..start]);
            let end = rest[start..]
                .find('}')
                .map_or(rest.len(), |i| start + i + 1);
            rest = &rest[end..];
        }
        out.push_str(rest);
        out
    }

    #[test]
    fn colors_live_in_the_root_blocks_only() {
        let modules = [
            super::CSS,
            crate::text::CSS,
            crate::feedback::CSS,
            crate::input::CSS,
            crate::wizard::CSS,
            crate::magic_button::CSS,
            crate::carousel::CSS,
            crate::avatar::CSS,
        ];
        for css in modules {
            let rest = without_root_blocks(css);
            assert!(
                !rest.contains('#') || rest.matches('#').count() == rest.matches("#000").count()
            );
            assert!(!rest.contains("rgb"), "hard-coded color: {rest}");
        }
    }

    #[test]
    fn font_family_is_only_the_token_or_the_code_stack() {
        assert!(super::CSS.contains(
            r#"--pu-font: "Helvetica Neue", Helvetica, Arial, "Liberation Sans", "Nimbus Sans", sans-serif;"#
        ));
        let css = crate::style::stylesheet();
        let mut found = 0;
        for declaration in css.split([';', '{', '}']) {
            let declaration = declaration.trim();
            if let Some(value) = declaration.strip_prefix("font-family:") {
                found += 1;
                let value = value.trim();
                assert!(
                    value == "var(--pu-font)" || value == "var(--pu-mono)",
                    "font-family not from a token: {value}"
                );
            } else if let Some(value) = declaration.strip_prefix("font:") {
                assert_eq!(value.trim(), "inherit", "font shorthand names a family");
            }
        }
        assert!(found > 0, "no font-family declarations were checked");
    }

    #[test]
    fn page_reserves_the_magic_button_footprint() {
        assert!(super::CSS.contains("--pu-magic-reserve"));
        assert!(super::CSS.contains("prefers-color-scheme: light"));
    }
}
