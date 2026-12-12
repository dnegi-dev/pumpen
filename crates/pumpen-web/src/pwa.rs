//! Service worker registration and update state. Owned by task #22.
//!
//! The shell calls `register_service_worker()` once at start, shows a banner while
//! `update_available()` is true and calls `apply_update()` when the user accepts.

// Used by the shell task (#37), not yet by `main`.
#![allow(dead_code)]

use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{ServiceWorker, ServiceWorkerContainer, ServiceWorkerRegistration};

thread_local! {
    static UPDATE: RwSignal<bool> = RwSignal::new(false);
    static WAITING: std::cell::RefCell<Option<ServiceWorker>> = const { std::cell::RefCell::new(None) };
}

/// True once a new worker has installed and waits to take over.
pub fn update_available() -> ReadSignal<bool> {
    UPDATE.with(|s| s.read_only())
}

fn container() -> Option<ServiceWorkerContainer> {
    web_sys::window().map(|w| w.navigator().service_worker())
}

/// Registers `sw.js` (relative to the page, so it works under a sub-path).
pub fn register_service_worker() {
    let Some(container) = container() else { return };
    wasm_bindgen_futures::spawn_local(async move {
        let promise = container.register("sw.js");
        let Ok(value) = wasm_bindgen_futures::JsFuture::from(promise).await else {
            return;
        };
        watch(value.unchecked_into());
    });
}

/// Marks an update when a worker is waiting while an older one controls the page.
fn watch(reg: ServiceWorkerRegistration) {
    let controlled = container().is_some_and(|c| c.controller().is_some());
    if controlled {
        mark_waiting(reg.waiting());
    }
    let reg2 = reg.clone();
    let on_found = Closure::<dyn FnMut()>::new(move || {
        let Some(worker) = reg2.installing() else {
            return;
        };
        let w = worker.clone();
        let on_state = Closure::<dyn FnMut()>::new(move || {
            let had_controller = container().is_some_and(|c| c.controller().is_some());
            let state = js_sys::Reflect::get(&w, &JsValue::from_str("state"))
                .ok()
                .and_then(|v| v.as_string());
            if state.as_deref() == Some("installed") && had_controller {
                mark_waiting(Some(w.clone()));
            }
        });
        worker.set_onstatechange(Some(on_state.as_ref().unchecked_ref()));
        on_state.forget();
    });
    reg.set_onupdatefound(Some(on_found.as_ref().unchecked_ref()));
    on_found.forget();
}

fn mark_waiting(worker: Option<ServiceWorker>) {
    if worker.is_some() {
        WAITING.with(|w| *w.borrow_mut() = worker);
        UPDATE.with(|s| s.set(true));
    }
}

/// Tells the waiting worker to take over, then reloads into the new version.
pub fn apply_update() {
    let reload = Closure::<dyn FnMut()>::new(|| {
        if let Some(w) = web_sys::window() {
            let _ = w.location().reload();
        }
    });
    if let Some(c) = container() {
        c.set_oncontrollerchange(Some(reload.as_ref().unchecked_ref()));
    }
    reload.forget();
    match WAITING.with(|w| w.borrow().clone()) {
        Some(worker) => {
            let _ = worker.post_message(&JsValue::from_str("skip-waiting"));
        }
        None => {
            if let Some(w) = web_sys::window() {
                let _ = w.location().reload();
            }
        }
    }
}
