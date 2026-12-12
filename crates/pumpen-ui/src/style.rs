//! Collects the CSS of all components into one stylesheet. Styling stays in Rust (ADR 0001).
//!
//! Each component module exports `pub const CSS: &str`. This function joins them in a fixed order;
//! the `Styles` component (task #21) injects the result once.

/// All component CSS joined into one string.
pub fn stylesheet() -> String {
    let mut css = String::new();
    css.push_str(crate::layout::CSS);
    css.push_str(crate::text::CSS);
    css.push_str(crate::feedback::CSS);
    css.push_str(crate::input::CSS);
    css.push_str(crate::wizard::CSS);
    css.push_str(crate::magic_button::CSS);
    css.push_str(crate::carousel::CSS);
    css.push_str(crate::avatar::CSS);
    css.push_str(crate::camera::CSS);
    css
}

#[cfg(test)]
mod tests {
    use super::stylesheet;

    #[test]
    fn stylesheet_is_empty_until_components_add_css() {
        assert!(stylesheet().is_empty());
    }
}
