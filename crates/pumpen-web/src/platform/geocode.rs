//! Platform adapter `geocode`. Owned by task #91.
//!
//! Turns typed text into a position with the public OpenStreetMap search service Nominatim.
//! One `fetch` per call, no retry. The browser sends the page's origin, which identifies the app
//! to the service. Callers must keep to one request per second (`pumpen_core::geocode`).

use js_sys::encode_uri_component;
use pumpen_core::geocode::{GeocodeError, parse_search_response};
use pumpen_core::gym::GeoPoint;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, RequestInit, Response};

const SEARCH_URL: &str = "https://nominatim.openstreetmap.org/search?format=jsonv2&limit=1&q=";
/// How long to wait for the answer.
const TIMEOUT_MS: i32 = 10_000;

/// Looks `address` up. `Ok(None)` means the service found nothing.
pub async fn find_position(address: &str) -> Result<Option<GeoPoint>, GeocodeError> {
    let window = web_sys::window().ok_or(GeocodeError::Offline)?;
    let controller = AbortController::new().map_err(|_| GeocodeError::Offline)?;
    let init = RequestInit::new();
    init.set_signal(Some(&controller.signal()));

    let timed_out = std::rc::Rc::new(std::cell::Cell::new(false));
    let on_timeout = {
        let controller = controller.clone();
        let timed_out = timed_out.clone();
        Closure::once_into_js(move || {
            timed_out.set(true);
            controller.abort();
        })
    };
    let timer = window
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            on_timeout.unchecked_ref(),
            TIMEOUT_MS,
        )
        .ok();
    let result = fetch_text(&window, address, &init).await;
    if let Some(id) = timer {
        window.clear_timeout_with_handle(id);
    }
    match result {
        Err(_) if timed_out.get() => Err(GeocodeError::Timeout),
        Err(e) => Err(e),
        Ok(text) => parse_search_response(&text),
    }
}

async fn fetch_text(
    window: &web_sys::Window,
    address: &str,
    init: &RequestInit,
) -> Result<String, GeocodeError> {
    let url = format!("{SEARCH_URL}{}", encode_uri_component(address));
    let response = JsFuture::from(window.fetch_with_str_and_init(&url, init))
        .await
        .map_err(|_| GeocodeError::Offline)?;
    let response: Response = response.dyn_into().map_err(|_| GeocodeError::BadResponse)?;
    if !response.ok() {
        return Err(GeocodeError::Http(response.status()));
    }
    let text = response.text().map_err(|_| GeocodeError::BadResponse)?;
    // A timeout while the body still arrives aborts this read as well.
    JsFuture::from(text)
        .await
        .ok()
        .and_then(|v| v.as_string())
        .ok_or(GeocodeError::Offline)
}
