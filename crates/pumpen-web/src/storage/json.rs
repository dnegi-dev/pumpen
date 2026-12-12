//! Records are stored as plain JavaScript objects made from their serde JSON.

use wasm_bindgen::JsValue;

use super::error::StorageError;

/// JSON value to a JavaScript object that IndexedDB can store.
pub(super) fn to_js(value: &serde_json::Value) -> Result<JsValue, StorageError> {
    let text = serde_json::to_string(value)?;
    js_sys::JSON::parse(&text).map_err(|e| StorageError::Json(format!("{e:?}")))
}

/// Stored JavaScript object back to a JSON value.
pub(super) fn from_js(value: &JsValue) -> Result<serde_json::Value, StorageError> {
    let text = js_sys::JSON::stringify(value)
        .map_err(|e| StorageError::Json(format!("{e:?}")))?
        .as_string()
        .ok_or_else(|| StorageError::Json("value has no JSON form".into()))?;
    Ok(serde_json::from_str(&text)?)
}
