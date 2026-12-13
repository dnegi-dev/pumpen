# 0011 – Reach browser APIs from Rust with `web-sys`, `js-sys` and `wasm-bindgen`

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-12 |
| Deciders | dnegi-dev |
| Resolves | — (crate ADR required by the [Definition of Done](../definition-of-done.md)) |
| Quality goals | 1, 2 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — |

## Context

[ADR 0001](0001-rust-core-with-leptos-ui.md) fixes Rust only, with Leptos compiled to WebAssembly. Camera, storage, geolocation, sharing, pointer events and the service worker are browser APIs. Rust reaches them through a small set of crates, and every new crate needs its own ADR. `leptos`, `idb` ([ADR 0003](0003-indexeddb-records-saved-immediately.md)), `serde` and `serde_json` ([ADR 0004](0004-json-backup-and-sets-csv-export.md)) and `rqrr` ([ADR 0007](0007-identify-machines-offline-with-qr-number-and-catalog.md)) already have theirs.

## Decision drivers

1. Rust only, no JavaScript glue written by hand
2. The crates Leptos and `idb` already depend on, so no second binding layer
3. Browser code stays out of `pumpen-core` ([ADR 0001](0001-rust-core-with-leptos-ui.md))

## Options considered

### Option A – `web-sys`, `js-sys`, `wasm-bindgen`, `wasm-bindgen-futures`, `console_error_panic_hook`

- Good: they are the standard bindings and are already in the dependency tree through Leptos and `idb`.
- Good: `web-sys` features are opt-in, so only the APIs pumpen uses end up in the binary.
- Bad: the API surface follows the web IDL, so calls are verbose.

### Option B – `gloo` wrapper crates

- Good: friendlier APIs for timers, events and storage.
- Bad: another layer and more crates to pin, and `gloo-*` is on the list of crates `pumpen-core` must not use. It adds little for the few APIs pumpen needs.

## Decision

We use **Option A**, pinned exactly ([ADR 0002](0002-pin-dependencies-and-cache-in-ci.md)). The crates are listed in `pumpen-web` only, and in `pumpen-ui` for `web-sys` where a component needs it. `pumpen-core` lists none of them. `console_error_panic_hook` shows Rust panics in the browser console. The `wasm-bindgen` CLI that Trunk downloads matches the crate version in `Cargo.lock`.

## Consequences

- Positive: no extra crates beyond what the dependency tree already holds.
- Negative: each `web-sys` feature must be named in `Cargo.toml`. The scaffold declares a starting set, and tasks add features on a single sorted line.
- Negative: `get_image_data` is unstable in `web-sys`; it is called through `js_sys::Reflect` and no cfg flag is set ([ADR 0007](0007-identify-machines-offline-with-qr-number-and-catalog.md)).
- Follow-up: none.

## Enforcement

- **Review:** the [Definition of Done](../definition-of-done.md) item that `pumpen-core` lists no browser crate (`web-sys`, `js-sys`, `wasm-bindgen`, `gloo-*`).
