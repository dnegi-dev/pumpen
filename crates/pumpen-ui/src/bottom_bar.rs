//! A fixed bar at the bottom of the screen with a Back and a Next button and, optionally, a
//! middle button. Generic, no domain
//! words (ADR 0010). Both react to a plain tap (ADR 0012).
//!
//! The bar keeps clear of the home indicator with `env(safe-area-inset-bottom)` and sits below
//! the `Dialog` layer. `Page` reserves its height through `--pu-bar-reserve` while a bar is shown.
//! The buttons share one row while they fit; at large UI sizes the row wraps so that every label
//! stays visible, and the bar reports its real height as `--pu-bar-reserve`.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-bar {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 400;
  box-sizing: border-box;
  display: flex;
  flex-direction: row;
  flex-wrap: wrap;
  gap: var(--pu-gap-m);
  padding: var(--pu-space-3) calc(var(--pu-pad) + env(safe-area-inset-right)) calc(var(--pu-space-3) + env(safe-area-inset-bottom, 0px)) calc(var(--pu-pad) + env(safe-area-inset-left));
  background: var(--pu-surface);
  box-shadow: 0 -1px 0 var(--pu-border);
}
.pu-bar-slot {
  flex: 1 1 5.5rem;
  min-width: min(100%, var(--pu-touch));
  display: flex;
}
.pu-bar .pu-bar-button {
  flex: 1 1 auto;
  min-height: 3.5rem;
  width: 100%;
  padding: 0.25rem 0.5rem;
  overflow-wrap: anywhere;
  line-height: var(--pu-leading-body);
}
"##;

/// The value of `--pu-bar-reserve` for a bar of `height` CSS px.
fn reserve_value(height: i32) -> String {
    format!("{height}px")
}

/// Keeps `--pu-bar-reserve` on the root element equal to the real height of `bar`, also while
/// the bar wraps. Returns the observer and its callback; the property is removed on cleanup.
pub(crate) fn watch_height(
    bar: web_sys::HtmlElement,
) -> Option<(web_sys::ResizeObserver, Closure<dyn FnMut()>)> {
    let root = web_sys::window()?.document()?.document_element()?;
    let root: web_sys::HtmlElement = root.dyn_into().ok()?;
    let observed = bar.clone();
    let update = move || {
        let _ = root
            .style()
            .set_property("--pu-bar-reserve", &reserve_value(bar.offset_height()));
    };
    update();
    let callback = Closure::<dyn FnMut()>::new(update);
    let resize = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()).ok()?;
    resize.observe(&observed);
    Some((resize, callback))
}

/// Reports the height of the panel behind `node` as `--pu-bar-reserve` while it is mounted.
pub(crate) fn reserve_height<E>(node: NodeRef<E>)
where
    E: leptos::html::ElementType + 'static,
    E::Output: Clone + Into<web_sys::HtmlElement> + JsCast + 'static,
{
    let watch = StoredValue::<
        Option<(web_sys::ResizeObserver, Closure<dyn FnMut()>)>,
        LocalStorage,
    >::new_local(None);
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            watch.set_value(watch_height(el.into()));
        }
    });
    on_cleanup(move || {
        watch.try_with_value(|w| {
            if let Some((resize, _)) = w {
                resize.disconnect();
            }
        });
        if let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = root.style().remove_property("--pu-bar-reserve");
        }
    });
}

/// One button of a `BottomBar`.
#[derive(Clone)]
pub struct BarAction {
    pub label: String,
    pub enabled: Signal<bool>,
    pub on_press: Callback<()>,
}

impl BarAction {
    /// An enabled action with a label and a tap handler.
    pub fn new(label: impl Into<String>, on_press: Callback<()>) -> Self {
        Self {
            label: label.into(),
            enabled: Signal::stored(true),
            on_press,
        }
    }

    /// The same action, enabled only while `enabled` is true.
    pub fn enabled(mut self, enabled: impl Into<Signal<bool>>) -> Self {
        self.enabled = enabled.into();
        self
    }
}

fn slot(action: Option<BarAction>, class: &'static str) -> impl IntoView {
    action.map(|action| {
        let enabled = action.enabled;
        let on_press = action.on_press;
        view! {
            <button
                type="button"
                class=class
                disabled=move || !enabled.get()
                on:click=move |_| on_press.run(())
            >
                {action.label}
            </button>
        }
    })
}

/// The bar. A hidden side (`None`) leaves its half empty. The optional `middle` button sits
/// between the two and is left out while it is `None`, so a bar without it keeps two buttons.
#[component]
pub fn BottomBar(
    #[prop(into)] back: Signal<Option<BarAction>>,
    #[prop(optional, into)] middle: Signal<Option<BarAction>>,
    #[prop(into)] next: Signal<Option<BarAction>>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Nav>::new();
    reserve_height(node);
    view! {
        <nav class="pu-bar" node_ref=node>
            <div class="pu-bar-slot">
                {move || slot(back.get(), "pu-button pu-button-plain pu-bar-button")}
            </div>
            {move || {
                middle
                    .get()
                    .map(|action| {
                        view! {
                            <div class="pu-bar-slot">
                                {slot(Some(action), "pu-button pu-button-primary pu-bar-button")}
                            </div>
                        }
                    })
            }}
            <div class="pu-bar-slot">
                {move || slot(next.get(), "pu-button pu-button-primary pu-bar-button")}
            </div>
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_keeps_clear_of_the_home_indicator_and_below_dialogs() {
        assert!(CSS.contains("env(safe-area-inset-bottom"));
        assert!(CSS.contains("min-height: 3.5rem"));
        let z: u32 = CSS
            .split("z-index:")
            .nth(1)
            .and_then(|s| s.split(';').next())
            .and_then(|s| s.trim().parse().ok())
            .expect("a z-index");
        assert!(z < 1000, "the dialog layer is 1000");
    }

    #[test]
    fn css_wraps_the_row_so_labels_stay_visible() {
        assert!(CSS.contains("flex-wrap: wrap"));
        assert!(CSS.contains("flex: 1 1 5.5rem"));
        assert!(CSS.contains("overflow-wrap: anywhere"));
        assert!(CSS.contains("padding: 0.25rem 0.5rem"));
        assert!(!CSS.contains("flex: 1 1 0"));
    }

    #[test]
    fn reserve_follows_the_bar_height() {
        assert_eq!(reserve_value(104), "104px");
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("bottom_bar.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
