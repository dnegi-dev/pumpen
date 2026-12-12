//! pumpen app: screens and browser adapters, built with Trunk (ADR 0001).
//!
//! Every module below is owned by one task; see `docs/tasks/v0.1-plan.md`.

mod app;
mod nav;
mod platform;
mod pwa;
mod screens;
mod state;
mod storage;

use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    // The update signal is created on first use, so create it here, outside any screen. Else it
    // is owned by the first screen that reads it and disposed with that screen.
    let _ = pwa::update_available();
    pwa::register_service_worker();
    mount_to_body(app::App);
}
