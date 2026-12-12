# 0018 – Cargo workspace, CI and empty module skeleton

| Field | Value |
| --- | --- |
| Issue | #18 |
| Related | [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md), [ADR 0002](../adr/0002-pin-dependencies-and-cache-in-ci.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [Definition of Done §1](../definition-of-done.md) |

## Goal

A Cargo workspace with the three crates builds, tests and lints in CI, and every later task has its own empty file to fill. Parallel workers then never edit the same file.

## Context

- **Release:** v0.1, wave 0 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** none. Start only when these are merged.
- **Files you own:** the whole skeleton described below.
- No Rust code exists yet. The crates and their rules are fixed by [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) and [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md): `pumpen-core` (pure Rust), `pumpen-ui` (generic Leptos components), `pumpen-web` (screens and browser adapters, Trunk entry point).
- The Definition of Done says the PR that adds the first Rust code also adds the four Rust checks to CI. Adding them to the *required* checks of the `main` ruleset is the owner's step; the PR description says so.
- Pins follow [ADR 0002](../adr/0002-pin-dependencies-and-cache-in-ci.md). Look up the current exact versions on crates.io and the Rust release page when you write the files: Leptos `=0.8.23` (stable, named in [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md)), the newest stable Rust toolchain, Trunk, the `wasm-bindgen` CLI equal to the crate version in `Cargo.lock`.
- **Styling stays in Rust.** The only non-Rust source files allowed are the ones in the [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) exceptions table, so CSS is not a file. Each `pumpen-ui` module exports `pub const CSS: &str` and `pumpen-ui/src/style.rs` concatenates them in `pub fn stylesheet() -> String`. A `Styles` component (added by the layout task) injects it once.
- **Parallel-work rules** go into `docs/tasks/v0.1-plan.md` (already written by the planning PR) and are repeated in AGENTS.md by this task: one task owns its files only; workers never edit `lib.rs`, `style.rs` or another task's file; on a `Cargo.lock` conflict take main's file and run `cargo check --workspace` (never `cargo update`).

## Dependencies to declare now

- `pumpen-core`: `serde` (derive), `serde_json`, `rqrr` (`default-features = false`, per [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md)).
- `pumpen-ui`: `leptos` (feature `csr`), `web-sys`.
- `pumpen-web`: `leptos` (feature `csr`), `pumpen-core`, `pumpen-ui`, `idb` ([ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md)), `serde_json`, `js-sys`, `wasm-bindgen`, `wasm-bindgen-futures`, `web-sys`, `console_error_panic_hook`.
- `web-sys` features, a starting set (check exact names when compiling): `Window`, `Document`, `Element`, `HtmlElement`, `HtmlInputElement`, `HtmlVideoElement`, `HtmlCanvasElement`, `CanvasRenderingContext2d`, `ImageData`, `ImageBitmap`, `Blob`, `BlobPropertyBag`, `File`, `FileList`, `FileReader`, `Url`, `Navigator`, `MediaDevices`, `MediaStream`, `MediaStreamTrack`, `MediaStreamConstraints`, `Geolocation`, `GeolocationPosition`, `GeolocationCoordinates`, `GeolocationPositionError`, `PositionOptions`, `History`, `Location`, `PointerEvent`, `Event`, `EventTarget`, `ServiceWorkerContainer`, `ServiceWorkerRegistration`, `ServiceWorker`, `Crypto`, `StorageManager`, `ShareData`, `Clipboard`.
- A new crate that is not listed here needs its own ADR. This task writes **ADR 0011** for the web platform crates (`web-sys`, `js-sys`, `wasm-bindgen`, `wasm-bindgen-futures`, `console_error_panic_hook`) from the ADR template.

## Module skeleton (every file is created empty with its `//!` line)

- `pumpen-core/src`: `record.rs`, `ports.rs`, `memory.rs`, `testing.rs`, `units.rs`, `kinds.rs`, `migration.rs`, `weights.rs`, `settings.rs`, `person.rs`, `gym.rs`, `exercise.rs`, `catalog.rs`, `machine.rs`, `qr.rs`, `plan.rs`, `workout.rs`, `logging.rs`, `backup.rs`, `csv.rs`.
- `pumpen-ui/src`: `style.rs`, `gesture.rs`, `layout.rs`, `text.rs`, `feedback.rs`, `input.rs`, `wizard.rs`, `magic_button.rs`, `carousel.rs`, `avatar.rs`, `camera.rs`. Every file except `gesture.rs` and `style.rs` has `pub const CSS: &str = "";`.
- `pumpen-web/src`: `main.rs`, `app.rs`, `nav.rs`, `state.rs`, `pwa.rs`, `storage/mod.rs`, `platform/mod.rs` with `clock.rs`, `ids.rs`, `share.rs`, `geo.rs`, `files.rs`, `camera.rs`, `image.rs`, and `screens/mod.rs` with `home.rs`, `first_start.rs`, `identify.rs`, `machine.rs`, `start.rs`, `workout.rs`, `plan.rs`, `backup.rs`, `reminder.rs`.

## Acceptance criteria

1. **Given** a fresh clone, **when** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` and `trunk build --release` run, **then** all four succeed with 0 warnings. Check: test (CI)
2. **Given** a pull request, **when** CI runs, **then** four jobs named exactly `fmt`, `clippy`, `test` and `trunk-build` report, using only `actions/*` actions pinned to a full SHA with a `# vX.Y.Z` comment, a fixed `ubuntu-24.04` runner and caches keyed as in [ADR 0002](../adr/0002-pin-dependencies-and-cache-in-ci.md). Check: test (CI)
3. **Given** the three `Cargo.toml` files, **when** they are read, **then** `pumpen-core` lists no `leptos`, `web-sys`, `js-sys`, `wasm-bindgen` or `gloo-*`; `pumpen-ui` lists neither `pumpen-core` nor `pumpen-web`; every dependency is `=x.y.z`. Check: review
4. **Given** the module skeleton below, **when** a task worker opens its own file, **then** the file exists, is declared in its crate's `lib.rs`, and starts with a `//!` line naming the owning task issue. Check: review
5. **Given** `pumpen-core/Cargo.toml` and `pumpen-web/Cargo.toml`, **when** they are read, **then** all dependencies that later tasks need are already declared and pinned (list below), so parallel PRs rarely touch the manifests. Check: review
6. **Given** `pumpen-web` built by Trunk, **when** the page is opened, **then** it mounts and shows the text "pumpen" through `view! { "pumpen" }` (no HTML tag). Check: phone
7. **Given** `.github/dependabot.yml`, **when** it is read, **then** it also has a weekly `cargo` entry for `/`. Check: review
8. **Given** AGENTS.md, **when** it is read, **then** it lists the four Rust commands, the parallel-work rules and the CSS-in-Rust rule. Check: review
9. **Given** the Definition of Done table, **when** it is read, **then** the four Rust checks are marked active "now". Check: review

## Out of scope

- Any domain code, any component, the PWA files and the Pages deploy (those are their own tasks).
- Adding the checks to the ruleset (owner).

## Deviations

- **Trunk runs in `crates/pumpen-web`.** Trunk 0.22.2 finds the root package from the working directory, so a root `index.html` fails with "could not find the root package". `index.html` and a `Trunk.toml` (`dist = "../../dist"`) are in `crates/pumpen-web/`, and the build command is `cd crates/pumpen-web && trunk build --release --locked`. Task #22 owns these two files at that path.
- **Toolchain 1.100.1** (newest stable on 2026-12-12). It has a new `unused_dependencies` cargo lint that warns for dependencies declared up front, so the workspace sets `[workspace.lints.cargo] unused_dependencies = "allow"` with a comment to remove it when v0.1 uses them all. The `web-sys` feature list was adjusted: `Coordinates`, `Blob` and `BlobPropertyBag` were added and `Position`-style names follow the current `web-sys` naming.
- **Web crate has no `lib.rs`.** `pumpen-web` is a binary, so its modules are declared in `main.rs`. The rule "do not edit `lib.rs`" applies to `main.rs` of `pumpen-web` as well, except for the shell task (#37) which owns it.
- **Extra files:** `.gitignore` (`/target`, `/dist`), `Cargo.lock`, and ADR 0011 (`docs/adr/0011-web-platform-crates.md`).
- **Trunk install in CI** downloads the pinned release tarball from GitHub and checks its SHA-256 instead of using a third-party action.
- **Ruleset:** the four checks are not required yet; they can be added after this PR's first run.
