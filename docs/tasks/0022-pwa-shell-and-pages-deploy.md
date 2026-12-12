# 0022 – PWA shell: manifest, service worker, update flow and GitHub Pages deploy

| Field | Value |
| --- | --- |
| Issue | #22 |
| Related | [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md), [ADR 0002](../adr/0002-pin-dependencies-and-cache-in-ci.md), [overview §5](../architecture/overview.md#5-constraints) |

## Goal

pumpen can be installed to the home screen on iOS and Android, starts offline, and is published on GitHub Pages by CI.

## Context

- **Release:** v0.1, wave 1 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md). Start only when these are merged.
- **Files you own:** `crates/pumpen-web/index.html`, `crates/pumpen-web/manifest.webmanifest`, `crates/pumpen-web/sw.js`, `crates/pumpen-web/icons/`, `crates/pumpen-web/Trunk.toml`, `crates/pumpen-web/src/pwa.rs`, `.github/workflows/pages.yml`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) allows exactly four non-Rust files: `index.html`, `manifest.webmanifest`, `sw.js` (hand-written, no imports, caching and update logic only) and the generated glue. Registration and update handling are Rust in `pwa.rs` via `web-sys`.
- The site lives under a repository sub-path on GitHub Pages, so Trunk builds with a public URL (`/pumpen/`) and every path in the manifest and `sw.js` is relative.
- Only `actions/*` actions are allowed, pinned to a full SHA ([ADR 0002](../adr/0002-pin-dependencies-and-cache-in-ci.md)). Use `actions/upload-pages-artifact` and `actions/deploy-pages`.
- The shell task (navigation) will show the "update ready" banner; this task provides the state it reads.

## Contract for `pwa.rs`

- `register_service_worker()` (call once at start), `update_available() -> ReadSignal<bool>`, `apply_update()` (tells the waiting worker to take over, then reloads).

## Acceptance criteria

1. **Given** the deployed site on an iPhone and an Android phone, **when** "Add to Home Screen" is used, **then** pumpen installs with name, icon and standalone display. Check: phone
2. **Given** the installed app was opened once online, **when** the phone is put in airplane mode and the app is opened, **then** it starts and shows its first screen. Check: phone
3. **Given** a new version is deployed, **when** the installed app is opened and the new worker has installed, **then** `update_available()` becomes true, and `apply_update()` reloads into the new version. Check: phone
4. **Given** a push to `main`, **when** the Pages workflow runs, **then** it builds with `trunk build --release --locked --public-url /pumpen/` inside `crates/pumpen-web` and deploys the `dist` folder, with `permissions` limited to `contents: read`, `pages: write`, `id-token: write`. Check: test (CI)
5. **Given** `sw.js`, **when** it is read, **then** it has no `import`, no domain logic and a versioned cache name; old caches are deleted on activate. Check: review

## Out of scope

- Showing the update banner (shell task).
- Push notifications, background sync.
- Enabling Pages in the repository settings: the owner sets the source to "GitHub Actions" once.

## Deviations

none
