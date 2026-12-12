//! Video view. Owned by task #36.
//!
//! A muted, inline `<video>` that fills its parent. `pumpen-web` starts a camera stream in it and
//! reads frames from it; this module only shows it. It has no camera logic and no domain words.

use leptos::html;
use leptos::prelude::*;

/// A video element that fills its parent. `on_ready` runs once with the element after it is in
/// the page, so the caller can attach a camera stream to it.
///
/// It is muted and `playsinline`, which iPhone Safari needs to show a live view inline.
#[component]
pub fn VideoView(on_ready: Callback<web_sys::HtmlVideoElement>) -> impl IntoView {
    let node = NodeRef::<html::Video>::new();
    Effect::new(move |_| {
        if let Some(video) = node.get() {
            on_ready.run(video);
        }
    });
    view! {
        <video
            class="video-view"
            node_ref=node
            autoplay=true
            prop:muted=true
            playsinline=true
        ></video>
    }
}

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str =
    ".video-view{display:block;width:100%;height:100%;object-fit:cover;background:#000}";
