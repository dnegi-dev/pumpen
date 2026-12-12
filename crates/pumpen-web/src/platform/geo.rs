//! Platform adapter `geo`. Owned by task #30.
#![allow(dead_code)] // Unused until the machine screens use it.

use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::PositionOptions;

/// One position fix. Local stand-in for the core's `GeoPoint` (task #25).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    pub lat: f64,
    pub lon: f64,
}

/// Why no fix was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeoError {
    /// The user or the browser refused permission.
    Denied,
    /// The device could not work out a position, or has no geolocation.
    Unavailable,
    /// No fix within the time limit.
    Timeout,
}

fn map_code(code: u32) -> GeoError {
    match code {
        1 => GeoError::Denied,
        3 => GeoError::Timeout,
        _ => GeoError::Unavailable,
    }
}

/// One position fix, waiting at most `timeout_ms`. The position is returned
/// to the caller only; nothing is stored or sent.
pub async fn current_position(timeout_ms: u32) -> Result<GeoPoint, GeoError> {
    let geo = web_sys::window()
        .and_then(|w| w.navigator().geolocation().ok())
        .ok_or(GeoError::Unavailable)?;
    let options = PositionOptions::new();
    options.set_timeout(timeout_ms);
    options.set_enable_high_accuracy(true);
    options.set_maximum_age(0);
    let promise = Promise::new(&mut |resolve: Function, reject: Function| {
        let ok = Closure::once_into_js(move |pos: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &pos);
        });
        let err = Closure::once_into_js(move |e: JsValue| {
            let _ = reject.call1(&JsValue::NULL, &e);
        });
        let _ = geo.get_current_position_with_error_callback_and_options(
            ok.unchecked_ref(),
            Some(err.unchecked_ref()),
            &options,
        );
    });
    match JsFuture::from(promise).await {
        Ok(pos) => {
            let coords = Reflect::get(&pos, &JsValue::from_str("coords"))
                .map_err(|_| GeoError::Unavailable)?;
            let num = |k: &str| {
                Reflect::get(&coords, &JsValue::from_str(k))
                    .ok()
                    .and_then(|v| v.as_f64())
                    .ok_or(GeoError::Unavailable)
            };
            Ok(GeoPoint {
                lat: num("latitude")?,
                lon: num("longitude")?,
            })
        }
        Err(e) => Err(Reflect::get(&e, &JsValue::from_str("code"))
            .ok()
            .and_then(|c| c.as_f64())
            .map(|c| map_code(c as u32))
            .unwrap_or(GeoError::Unavailable)),
    }
}
