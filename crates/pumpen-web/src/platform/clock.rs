//! Platform adapter `clock`. Owned by task #30.
#![allow(dead_code)] // Unused until the app shell wires the ports.

use pumpen_core::ports::Clock;
use pumpen_core::record::Timestamp;

/// Reads the time from the browser (`Date.now()`).
#[derive(Debug, Clone, Copy, Default)]
pub struct BrowserClock;

impl Clock for BrowserClock {
    fn now(&self) -> Timestamp {
        Timestamp(js_sys::Date::now() as i64)
    }
}
