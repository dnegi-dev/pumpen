//! Layout components: page, stack, row, spacer and image. Generic, no domain words (ADR 0010).
//!
//! This module also owns the one `:root` block of colors and sizes that every component reads.
//! Each color is written once as `light-dark(light, dark)`. `color-scheme` on the root picks the
//! side: both schemes follow the phone, and `data-theme="dark"` or `"light"` overrides it.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
:root {
  color-scheme: light dark;
  --pu-bg: light-dark(#f4f6fa, #0f1115);
  --pu-surface: light-dark(#ffffff, #1a1d24);
  --pu-surface-raised: light-dark(#ffffff, #242833);
  --pu-border: light-dark(#dce0e8, #2d323e);
  --pu-outline: light-dark(#7a8294, #6b7384);
  --pu-fg: light-dark(#14161c, #f2f4f8);
  --pu-muted: light-dark(#566073, #a4abb8);
  --pu-accent: light-dark(#2150e0, #3566f0);
  --pu-accent-fg: #ffffff;
  --pu-accent-text: light-dark(#1a44c4, #8fb0ff);
  --pu-accent-tint: light-dark(rgba(33, 80, 224, 0.12), rgba(53, 102, 240, 0.24));
  --pu-danger: light-dark(#c62828, #ff6b6b);
  --pu-danger-fg: light-dark(#ffffff, #1c0606);
  --pu-track: light-dark(#b9c0cd, #3a4050);
  --pu-knob: #ffffff;
  --pu-on-color: #ffffff;
  --pu-scrim: light-dark(rgba(20, 22, 28, 0.45), rgba(0, 0, 0, 0.6));
  --pu-shadow-color: light-dark(rgba(20, 30, 60, 0.16), rgba(0, 0, 0, 0.45));
  --pu-shadow-1: 0 1px 2px var(--pu-shadow-color);
  --pu-shadow-2: 0 6px 18px var(--pu-shadow-color);
  --pu-success: light-dark(#0f7a4a, #4fd296);
  --pu-success-tint: light-dark(#daf4e6, #123626);
  --pu-success-fg: light-dark(#ffffff, #08150e);
  --pu-reward: light-dark(#805300, #ffcb52);
  --pu-reward-tint: light-dark(#fff0c9, #3a2c0b);
  --pu-tag-1: light-dark(#d7e6ff, #1d2f57);
  --pu-tag-1-fg: light-dark(#0b3f8f, #b9d0ff);
  --pu-tag-2: light-dark(#ffe0cc, #4a2714);
  --pu-tag-2-fg: light-dark(#8a3500, #ffc4a0);
  --pu-tag-3: light-dark(#d8f3df, #143d27);
  --pu-tag-3-fg: light-dark(#0d5a2c, #a9e8c0);
  --pu-tag-4: light-dark(#ffd9e2, #4d1a29);
  --pu-tag-4-fg: light-dark(#8f1237, #ffbccd);
  --pu-tag-5: light-dark(#fff0c2, #3f310a);
  --pu-tag-5-fg: light-dark(#6d4a00, #ffdf85);
  --pu-tag-6: light-dark(#e9defc, #33215c);
  --pu-tag-6-fg: light-dark(#4d2496, #d6c2ff);
  --pu-primary: var(--pu-accent);
  --pu-primary-fg: var(--pu-accent-fg);
  --pu-touch: 3rem;
  --pu-pad: 1rem;
  --pu-space-1: 0.25rem;
  --pu-space-2: 0.5rem;
  --pu-space-3: 0.75rem;
  --pu-space-4: 1rem;
  --pu-space-5: 1.5rem;
  --pu-space-6: 2rem;
  --pu-gap-s: var(--pu-space-2);
  --pu-gap-m: var(--pu-space-4);
  --pu-gap-l: var(--pu-space-5);
  --pu-radius-s: 0.5rem;
  --pu-radius-m: 0.875rem;
  --pu-radius-l: 1.375rem;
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
  --pu-magic-reserve: calc(9.5rem + env(safe-area-inset-bottom, 0px));
  --pu-bar-reserve: calc(3.5rem + 2 * var(--pu-space-3) + env(safe-area-inset-bottom, 0px));
  --pu-bottom-reserve: var(--pu-magic-reserve);
  --pu-ease: 400ms ease-in-out;
}
:root[data-theme="dark"] {
  color-scheme: dark;
}
:root[data-theme="light"] {
  color-scheme: light;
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
  height: 100vh;
  height: 100dvh;
  overflow-y: auto;
  padding-bottom: calc(var(--pu-pad) + var(--pu-bottom-reserve));
  scrollbar-width: thin;
  scrollbar-color: var(--pu-track) transparent;
}
.pu-page-scroll::-webkit-scrollbar {
  width: 0.5rem;
}
.pu-page-scroll::-webkit-scrollbar-thumb {
  border-radius: 0.25rem;
  background: var(--pu-track);
}
.pu-page-scroll > .pu-stack {
  flex: 1 0 auto;
}
.pu-scroll-fade {
  position: fixed;
  left: 0;
  right: 0;
  z-index: 5;
  height: 2.5rem;
  opacity: 0;
  pointer-events: none;
  transition: opacity 150ms ease-out;
}
.pu-scroll-fade-on {
  opacity: 1;
}
.pu-scroll-fade-top {
  top: 0;
  background: linear-gradient(to bottom, var(--pu-bg), transparent);
}
.pu-scroll-fade-bottom {
  bottom: var(--pu-bottom-reserve);
  background: linear-gradient(to top, var(--pu-bg), transparent);
}
:root:has(.pu-bar, .pu-tabbar, .pu-dock) {
  --pu-bottom-reserve: var(--pu-bar-reserve);
}
:root:has(.pu-bar, .pu-tabbar, .pu-dock) .pu-page {
  padding-bottom: calc(var(--pu-pad) + var(--pu-bar-reserve));
}
.pu-stack, .pu-row {
  display: flex;
  min-width: 0;
}
/* A button beside other things keeps its longest word inside. */
.pu-row > .pu-button {
  min-width: min-content;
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
.pu-image {
  display: block;
  flex: none;
  object-fit: cover;
}
.pu-image-round {
  border-radius: 50%;
}
"##;

/// Which color scheme the app shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorScheme {
    /// Follow the phone, the default.
    #[default]
    Auto,
    Dark,
    Light,
}

/// `theme-color` of the dark scheme, equal to `--pu-bg` there.
const THEME_DARK: &str = "#0f1115";
/// `theme-color` of the light scheme, equal to `--pu-bg` there.
const THEME_LIGHT: &str = "#f4f6fa";
/// Where the choice is kept so the page can apply it before the app starts.
const SCHEME_KEY: &str = "pu-color-scheme";

/// Shows `scheme` now: sets or removes `data-theme` on the root element, points both `theme-color`
/// meta tags at the chosen scheme (or back at their own scheme for `Auto`) and remembers the
/// choice in local storage, where `restore_color_scheme` reads it at the next start.
pub fn set_color_scheme(scheme: ColorScheme) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    if let Some(root) = document.document_element() {
        let _ = match scheme {
            ColorScheme::Auto => root.remove_attribute("data-theme"),
            ColorScheme::Dark => root.set_attribute("data-theme", "dark"),
            ColorScheme::Light => root.set_attribute("data-theme", "light"),
        };
    }
    if let Ok(metas) = document.query_selector_all(r#"meta[name="theme-color"]"#) {
        for i in 0..metas.length() {
            let Some(meta) = metas.item(i) else { continue };
            let Ok(meta) = meta.dyn_into::<web_sys::Element>() else {
                continue;
            };
            let color = match scheme {
                ColorScheme::Dark => THEME_DARK,
                ColorScheme::Light => THEME_LIGHT,
                ColorScheme::Auto => {
                    let light = meta
                        .get_attribute("media")
                        .is_some_and(|m| m.contains("light"));
                    if light { THEME_LIGHT } else { THEME_DARK }
                }
            };
            let _ = meta.set_attribute("content", color);
        }
    }
    if let Ok(Some(storage)) = window.local_storage() {
        let _ = match scheme {
            ColorScheme::Auto => storage.remove_item(SCHEME_KEY),
            ColorScheme::Dark => storage.set_item(SCHEME_KEY, "dark"),
            ColorScheme::Light => storage.set_item(SCHEME_KEY, "light"),
        };
    }
}

/// Shows the scheme that `set_color_scheme` remembered. Call it before the first screen is
/// mounted, so no frame shows the wrong colors.
pub fn restore_color_scheme() {
    let saved = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(SCHEME_KEY).ok().flatten());
    match saved.as_deref() {
        Some("dark") => set_color_scheme(ColorScheme::Dark),
        Some("light") => set_color_scheme(ColorScheme::Light),
        _ => {}
    }
}

/// Where the size is kept so it can be applied before the first screen.
const SCALE_KEY: &str = "pu-ui-scale";

/// Scales the whole UI to `percent` (100 is normal): sets the root `font-size`, and every size in
/// the CSS is in `rem`, so text, controls and spacing grow together. Remembers the value in local
/// storage for `restore_ui_scale`.
pub fn set_ui_scale(percent: u16) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Some(root) = window
        .document()
        .and_then(|d| d.document_element())
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = root
            .style()
            .set_property("font-size", &format!("{percent}%"));
    }
    if let Ok(Some(storage)) = window.local_storage() {
        let _ = if percent == 100 {
            storage.remove_item(SCALE_KEY)
        } else {
            storage.set_item(SCALE_KEY, &percent.to_string())
        };
    }
}

/// Shows the size that `set_ui_scale` remembered. Call it before the first screen is mounted.
pub fn restore_ui_scale() {
    let saved = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(SCALE_KEY).ok().flatten())
        .and_then(|v| v.parse::<u16>().ok());
    if let Some(percent) = saved.filter(|p| (50..=200).contains(p)) {
        set_ui_scale(percent);
    }
}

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

/// Which edges of a scroll area hide more content: `(above, below)`. A pixel of slack absorbs
/// fractional scroll positions.
fn scroll_edges(scroll_top: i32, scroll_height: i32, client_height: i32) -> (bool, bool) {
    let hidden_below = scroll_height - client_height - scroll_top;
    (scroll_top > 1, hidden_below > 1)
}

/// Keeps `above` and `below` in step with the scroll area `el`: on scroll, on a size change of
/// the area or of its children, and when children come or go. Returns the guard that stops it.
fn watch_scroll_edges(
    el: web_sys::HtmlElement,
    above: RwSignal<bool>,
    below: RwSignal<bool>,
) -> Option<ScrollWatch> {
    let update = {
        let el = el.clone();
        move || {
            let (a, b) = scroll_edges(el.scroll_top(), el.scroll_height(), el.client_height());
            above.try_set(a);
            below.try_set(b);
        }
    };
    update();
    let resize_el = el.clone();
    let callback = Closure::<dyn FnMut()>::new(update);
    let function = callback.as_ref().unchecked_ref();
    let resize = web_sys::ResizeObserver::new(function).ok()?;
    let mutation = web_sys::MutationObserver::new(function).ok()?;
    let observe_children = {
        let resize = resize.clone();
        move |parent: &web_sys::Element| {
            let mut child = parent.first_element_child();
            while let Some(c) = child {
                resize.observe(&c);
                child = c.next_element_sibling();
            }
        }
    };
    resize.observe(&resize_el);
    observe_children(&resize_el);
    let options = web_sys::MutationObserverInit::new();
    options.set_child_list(true);
    mutation.observe_with_options(&resize_el, &options).ok()?;
    Some(ScrollWatch {
        resize,
        mutation,
        _callback: callback,
    })
}

/// The observers of `watch_scroll_edges`; dropped with the page.
struct ScrollWatch {
    resize: web_sys::ResizeObserver,
    mutation: web_sys::MutationObserver,
    _callback: Closure<dyn FnMut()>,
}

impl ScrollWatch {
    fn stop(&self) {
        self.resize.disconnect();
        self.mutation.disconnect();
    }
}

/// The full-screen container of a screen. It keeps its content inside the safe areas
/// (`env(safe-area-inset-*)`) and never rubber-bands. Pass `scroll` only where the page may scroll:
/// the page is then exactly as high as the screen and scrolls inside, and a soft fade at the top
/// and bottom edge shows where more content is hidden. It sits above the space kept free for the
/// bar or the button, takes no taps, and is gone when everything fits.
#[component]
pub fn Page(#[prop(optional)] scroll: bool, children: Children) -> impl IntoView {
    let node = NodeRef::<leptos::html::Div>::new();
    let above = RwSignal::new(false);
    let below = RwSignal::new(false);
    let watch = StoredValue::<Option<ScrollWatch>, LocalStorage>::new_local(None);
    if scroll {
        Effect::new(move |_| {
            if let Some(el) = node.get() {
                let html: &web_sys::HtmlElement = &el;
                watch.set_value(watch_scroll_edges(html.clone(), above, below));
            }
        });
        on_cleanup(move || {
            watch.try_with_value(|w| {
                if let Some(w) = w {
                    w.stop();
                }
            });
        });
    }
    let on_scroll = move |_| {
        if let Some(el) = node.get_untracked() {
            let html: &web_sys::HtmlElement = &el;
            let (a, b) = scroll_edges(
                html.scroll_top(),
                html.scroll_height(),
                html.client_height(),
            );
            above.try_set(a);
            below.try_set(b);
        }
    };
    let fades = scroll.then(|| {
        view! {
            <div
                class="pu-scroll-fade pu-scroll-fade-top"
                class:pu-scroll-fade-on=move || above.get()
                aria-hidden="true"
            ></div>
            <div
                class="pu-scroll-fade pu-scroll-fade-bottom"
                class:pu-scroll-fade-on=move || below.get()
                aria-hidden="true"
            ></div>
        }
    });
    view! {
        <div class="pu-page" class:pu-page-scroll=scroll node_ref=node on:scroll=on_scroll>
            {children()}
        </div>
        {fades}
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
            crate::badge::CSS,
            crate::tab_bar::CSS,
            crate::sheet::CSS,
            crate::dock::CSS,
            crate::display::CSS,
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
        assert!(super::CSS.contains("color-scheme: light dark"));
    }

    #[test]
    fn each_palette_color_is_written_once() {
        assert!(!super::CSS.contains("prefers-color-scheme"));
        assert_eq!(super::CSS.matches("--pu-bg:").count(), 1);
        assert!(super::CSS.contains(&format!(
            "--pu-bg: light-dark({}, {})",
            super::THEME_LIGHT,
            super::THEME_DARK
        )));
        assert!(super::CSS.contains(r#":root[data-theme="dark"]"#));
        assert!(super::CSS.contains(r#":root[data-theme="light"]"#));
    }

    /// The light and dark hex value of a color token.
    fn token(name: &str) -> [[u8; 3]; 2] {
        let value = super::CSS
            .split(&format!("{name}: light-dark("))
            .nth(1)
            .and_then(|rest| rest.split(')').next())
            .unwrap_or_else(|| panic!("no hex token {name}"));
        let mut colors = value.split(',').map(|hex| {
            let n = u32::from_str_radix(hex.trim().trim_start_matches('#'), 16).expect(name);
            [(n >> 16) as u8, (n >> 8) as u8, n as u8]
        });
        [colors.next().expect(name), colors.next().expect(name)]
    }

    /// Relative luminance as in WCAG 2.
    fn luminance(rgb: [u8; 3]) -> f64 {
        let [r, g, b] = rgb.map(|c| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn text_on_the_new_color_tokens_has_enough_contrast() {
        let mut pairs: Vec<(String, String)> = [
            ("success-fg", "success"),
            ("success", "success-tint"),
            ("success", "bg"),
            ("success", "surface"),
            ("reward", "reward-tint"),
            ("reward", "bg"),
            ("reward", "surface"),
        ]
        .map(|(a, b)| (format!("--pu-{a}"), format!("--pu-{b}")))
        .to_vec();
        for i in 1..=6 {
            pairs.push((format!("--pu-tag-{i}-fg"), format!("--pu-tag-{i}")));
        }
        for (text, background) in pairs {
            let (t, b) = (token(&text), token(&background));
            for mode in 0..2 {
                let (x, y) = (luminance(t[mode]), luminance(b[mode]));
                let ratio = (x.max(y) + 0.05) / (x.min(y) + 0.05);
                assert!(
                    ratio >= 4.5,
                    "{text} on {background}, mode {mode}: {ratio:.2}"
                );
            }
        }
    }

    #[test]
    fn scroll_edges_show_the_hidden_side_only() {
        assert_eq!(super::scroll_edges(0, 800, 800), (false, false));
        assert_eq!(super::scroll_edges(0, 1200, 800), (false, true));
        assert_eq!(super::scroll_edges(200, 1200, 800), (true, true));
        assert_eq!(super::scroll_edges(400, 1200, 800), (true, false));
        assert_eq!(super::scroll_edges(0, 801, 800), (false, false));
    }
}
