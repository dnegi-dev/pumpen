# 0072 – Clean up after the v0.1 screens

| Field | Value |
| --- | --- |
| Issue | #72 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0011](../adr/0011-web-platform-crates.md), [v0.1 plan](v0.1-plan.md) |

## Goal

The loose ends the screen tasks left behind are tied up, so the code has one definition per thing and no lint exceptions that only existed to wait for a later task.

## Context

- **Release:** v0.1, wave 6 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#43](./0043-screen-workout.md), [#44](./0044-screen-plan-wizard.md) and [#45](./0045-screen-backup-and-restore.md). Start only when these are merged, because the dead-code allows can only go once the last screen uses the code.
- **Files you own:** `pumpen-web/src/screens/start.rs`, `pumpen-web/src/screens/first_start.rs`, `pumpen-web/src/pwa.rs`, `pumpen-web/src/storage/mod.rs`, `pumpen-web/src/storage/database.rs`, the `#![allow]` lines in `pumpen-web/src/nav.rs` and `pumpen-web/src/state.rs`, the workspace `Cargo.toml` lint table, `pumpen-web/Cargo.toml` (only to drop `serde` if it is no longer used), and ADR text. Do not touch `pumpen-ui`.
- Facts found while building the screens:
  - `screens/start.rs` (#42) keeps a private `AppSettings` record because #38 was not merged yet. `pumpen-core::logging::AppSettings` exists now.
  - `screens/first_start.rs` (#39) does not set `AppSettings.last_gym`, for the same reason.
  - `pwa::update_available()` (#22) creates its signal on first read, so the signal belongs to the first screen that reads it. When that screen unmounts the signal is disposed, and the next read panics ("accessed a reactive value that has already been disposed"). #37 works around it in `main.rs`.
  - `storage/mod.rs` has `#![allow(dead_code, unused_imports)]` (#29). `Database::close`, `replace_all`, `force_next_write_failure` and an unused `VersionChangeEvent` import were the reasons.
  - `nav.rs` and `state.rs` have `#![allow(dead_code)]` for the contract that screens use later.
  - The workspace lint table has `unused_dependencies = "allow"` for dependencies declared up front.
  - [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) and [ADR 0011](../adr/0011-web-platform-crates.md) still say `get_image_data` needs `--cfg=web_sys_unstable_apis`. #36 removed that cfg and calls the method through `js_sys::Reflect`.

## Acceptance criteria

1. **Given** `screens/start.rs`, **when** it reads or writes the settings record, **then** it uses `pumpen_core::logging::AppSettings` and keeps every other field it finds. Check: test
2. **Given** a fresh start where the wizard creates the first gym, **when** it finishes, **then** `last_gym` holds that gym. Check: test (pure helper) and phone
3. **Given** a screen that reads `pwa::update_available()` and is then unmounted, **when** another screen reads it, **then** it works and nothing panics. The workaround in `main.rs` is removed. Check: phone (open Home, open a screen, go back, repeat)
4. **Given** the code base, **when** `cargo clippy --workspace --all-targets --locked -- -D warnings` runs, **then** it passes with the `allow(dead_code)` and `allow(unused_imports)` lines removed from `storage/mod.rs`, `nav.rs` and `state.rs`, or each line left in place with a one-line reason naming the task that will use it. Check: test (CI)
5. **Given** the workspace `Cargo.toml`, **when** every declared dependency is used, **then** `unused_dependencies = "allow"` is removed; any dependency that is still unused is removed or listed with a reason. Check: test (CI)
6. **Given** ADR 0007 and ADR 0011, **when** they are read, **then** they say that `get_image_data` is called through `js_sys::Reflect` and no cfg flag is set. The decision stays in the ADR's history. Check: review
7. **Given** `pumpen-web/Cargo.toml`, **when** `serde` is no longer used by the web crate, **then** the line and its `Cargo.lock` entry are removed. Check: test (CI)

## Out of scope

- Any visual change. The look is tasks #73 to #76.
- Editing people, gyms and exercises, and a settings screen.
- Moving the active gym into shared state (own task later).

## Deviations

- `with_last_gym` is `pub(crate)` in `screens/start.rs` and the wizard imports it, so both screens share one helper. Its tests live in `start.rs`.
- `pwa::update_available()` now returns `Signal<bool>` (was `ReadSignal<bool>`). The state is an `ArcRwSignal`, which no screen's owner can dispose; each call wraps it in a `Signal::derive`.
- `Database::close` was removed (no caller). `force_next_write_failure` stays, with a one-line reason on a narrow `#[allow(dead_code)]`, and is no longer re-exported from `storage/mod.rs`.
- `unused_dependencies = "allow"` is gone. An empty `[workspace.lints.rust]` table remains because every crate has `[lints] workspace = true`.
- The `allow(dead_code)` in `pwa.rs` also went, since Home and `main` use everything there.
