//! Platform adapter `ids`. Owned by task #30.
#![allow(dead_code)] // Unused until the app shell wires the ports.

use js_sys::{Function, Reflect};
use pumpen_core::ports::IdSource;
use pumpen_core::record::RecordId;
use wasm_bindgen::{JsCast, JsValue};

/// Makes ids with `crypto.randomUUID()` (UUID v4).
#[derive(Debug, Clone, Copy, Default)]
pub struct BrowserIdSource;

impl BrowserIdSource {
    /// A fresh id, or a message saying why the browser cannot make one
    /// (`randomUUID` needs a secure context, https or localhost).
    pub fn try_new_id(&self) -> Result<RecordId, String> {
        let unavailable = || {
            "crypto.randomUUID is unavailable: the page needs a secure context (https)".to_string()
        };
        let crypto = Reflect::get(&js_sys::global(), &JsValue::from_str("crypto"))
            .ok()
            .filter(|c| !c.is_undefined() && !c.is_null())
            .ok_or_else(unavailable)?;
        let func: Function = Reflect::get(&crypto, &JsValue::from_str("randomUUID"))
            .ok()
            .and_then(|f| f.dyn_into().ok())
            .ok_or_else(unavailable)?;
        func.call0(&crypto)
            .ok()
            .and_then(|v| v.as_string())
            .map(RecordId::new)
            .ok_or_else(unavailable)
    }
}

impl IdSource for BrowserIdSource {
    /// Panics with the message of [`BrowserIdSource::try_new_id`] if the
    /// browser cannot make ids; the app cannot store anything without them.
    fn new_id(&self) -> RecordId {
        match self.try_new_id() {
            Ok(id) => id,
            Err(msg) => panic!("{msg}"),
        }
    }
}
