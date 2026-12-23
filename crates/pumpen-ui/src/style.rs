//! Collects the CSS of all components into one stylesheet. Styling stays in Rust (ADR 0001).
//!
//! Each component module exports `pub const CSS: &str`. This function joins them in a fixed order;
//! the `Styles` component (task #21) injects the result once.

use leptos::prelude::*;

/// Injects the whole stylesheet. Render it once, at the root of the app.
#[component]
pub fn Styles() -> impl IntoView {
    view! { <style>{stylesheet()}</style> }
}

/// All component CSS joined into one string.
pub fn stylesheet() -> String {
    let mut css = String::new();
    css.push_str(crate::layout::CSS);
    css.push_str(crate::text::CSS);
    css.push_str(crate::feedback::CSS);
    css.push_str(crate::input::CSS);
    css.push_str(crate::wizard::CSS);
    css.push_str(crate::magic_button::CSS);
    css.push_str(crate::bottom_bar::CSS);
    css.push_str(crate::carousel::CSS);
    css.push_str(crate::chart::CSS);
    css.push_str(crate::display::CSS);
    css.push_str(crate::avatar::CSS);
    css.push_str(crate::camera::CSS);
    css.push_str(crate::icon::CSS);
    css.push_str(crate::card::CSS);
    css.push_str(crate::menu::CSS);
    css.push_str(crate::motion::CSS);
    css.push_str(crate::swipe_row::CSS);
    css.push_str(crate::badge::CSS);
    css.push_str(crate::tab_bar::CSS);
    css.push_str(crate::sheet::CSS);
    css.push_str(crate::dock::CSS);
    css
}

#[cfg(test)]
mod tests {
    use super::stylesheet;

    #[test]
    fn stylesheet_has_the_component_classes() {
        let css = stylesheet();
        assert!(!css.is_empty());
        assert!(css.contains(".pu-page"));
        assert!(css.contains(".pu-button"));
        assert!(css.contains(".pu-dialog"));
        assert!(css.contains(".pu-list-item"));
    }
}
