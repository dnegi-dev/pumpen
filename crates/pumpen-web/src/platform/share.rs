//! Platform adapter `share`. Owned by task #30.
#![allow(dead_code)] // Unused until the export flow uses it.

use js_sys::{Array, Function, Object, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, HtmlElement, Url};

/// How `share_file` delivered the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareOutcome {
    /// The share sheet took the file (as the file, or as plain text).
    Shared,
    /// The browser downloaded the file.
    Downloaded,
    /// The user closed the share sheet.
    Cancelled,
}

fn get(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

fn set(target: &Object, key: &str, value: &JsValue) {
    let _ = Reflect::set(target, &JsValue::from_str(key), value);
}

/// `new File([content], name, { type: mime })`.
fn make_file(name: &str, mime: &str, content: &str) -> Option<JsValue> {
    let ctor: Function = get(&js_sys::global(), "File").dyn_into().ok()?;
    let parts = Array::of1(&JsValue::from_str(content));
    let opts = Object::new();
    set(&opts, "type", &JsValue::from_str(mime));
    let args = Array::of3(&parts, &JsValue::from_str(name), &opts);
    Reflect::construct(&ctor, &args).ok()
}

/// Share data holding one file.
fn file_data(file: &JsValue) -> Object {
    let data = Object::new();
    set(&data, "files", &Array::of1(file));
    data
}

/// Whether `navigator.canShare(data)` accepts it.
fn can_share(nav: &JsValue, data: &Object) -> bool {
    let f = get(nav, "canShare");
    f.dyn_ref::<Function>()
        .and_then(|f| f.call1(nav, data).ok())
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

enum Attempt {
    Shared,
    Cancelled,
    Failed,
}

/// Calls `navigator.share(data)`. Closing the sheet rejects with `AbortError`.
async fn try_share(nav: &JsValue, data: &Object) -> Attempt {
    let Some(f) = get(nav, "share").dyn_into::<Function>().ok() else {
        return Attempt::Failed;
    };
    let Ok(promise) = f.call1(nav, data) else {
        return Attempt::Failed;
    };
    let Ok(promise) = promise.dyn_into::<js_sys::Promise>() else {
        return Attempt::Failed;
    };
    match JsFuture::from(promise).await {
        Ok(_) => Attempt::Shared,
        Err(e) if get(&e, "name").as_string().as_deref() == Some("AbortError") => {
            Attempt::Cancelled
        }
        Err(_) => Attempt::Failed,
    }
}

/// Delivers a file: share sheet with the file, else the same content as
/// `text/plain`, else a download ([ADR 0004](../../../../docs/adr/0004-json-backup-and-sets-csv-export.md)).
/// Call it directly from a tap; browsers refuse sharing without a user gesture.
pub async fn share_file(name: &str, mime: &str, content: &str) -> ShareOutcome {
    if let Some(window) = web_sys::window() {
        let nav: JsValue = window.navigator().into();
        // 1. The file itself.
        if let Some(file) = make_file(name, mime, content) {
            let data = file_data(&file);
            if can_share(&nav, &data) {
                match try_share(&nav, &data).await {
                    Attempt::Shared => return ShareOutcome::Shared,
                    Attempt::Cancelled => return ShareOutcome::Cancelled,
                    Attempt::Failed => {}
                }
            }
        }
        // 2. The same content as a text/plain file (JSON type refused).
        let txt_name = if name.ends_with(".txt") {
            name.to_string()
        } else {
            format!("{name}.txt")
        };
        if let Some(file) = make_file(&txt_name, "text/plain", content) {
            let data = file_data(&file);
            if can_share(&nav, &data) {
                match try_share(&nav, &data).await {
                    Attempt::Shared => return ShareOutcome::Shared,
                    Attempt::Cancelled => return ShareOutcome::Cancelled,
                    Attempt::Failed => {}
                }
            }
        }
    }
    // 3. Download.
    if download(name, mime, content).is_ok() {
        ShareOutcome::Downloaded
    } else {
        // No way left to deliver; the caller shows the "nothing happened" state.
        ShareOutcome::Cancelled
    }
}

/// Saves the file through a temporary `<a download>` link.
fn download(name: &str, mime: &str, content: &str) -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|w| w.document())
        .ok_or_else(|| JsValue::from_str("no document"))?;
    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let blob =
        Blob::new_with_str_sequence_and_options(&Array::of1(&JsValue::from_str(content)), &opts)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let link: HtmlElement = document.create_element("a")?.dyn_into()?;
    link.set_attribute("href", &url)?;
    link.set_attribute("download", name)?;
    link.style().set_property("display", "none")?;
    let body = document
        .body()
        .ok_or_else(|| JsValue::from_str("no body"))?;
    body.append_child(&link)?;
    link.click();
    link.remove();
    // Revoke later so the browser has started the download.
    let revoke = wasm_bindgen::closure::Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&url);
    });
    web_sys::window()
        .ok_or_else(|| JsValue::from_str("no window"))?
        .set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 10_000)?;
    Ok(())
}
