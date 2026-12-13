# Definition of Done

A **task** (a spec in `docs/tasks/` with its GitHub issue, see the [task template](tasks/TEMPLATE.md)) is done when the PR that finishes it meets every item below. An item that doesn't apply is marked "N/A" with a short reason. PRs that don't finish a task only need the automated checks, which GitHub enforces on every PR anyway.

The proof is the checklist in the [PR template](../.github/pull_request_template.md).

## 1. Automated checks

These must be green before the PR can merge. GitHub enforces them through the ruleset on `main`.

| Check | Command | Active |
| --- | --- | --- |
| Markdown lint | `npx --yes markdownlint-cli2@0.24.2 "**/*.md"` | now |
| Formatting | `cargo fmt --all --check` | now |
| Lints, 0 warnings | `cargo clippy --workspace --all-targets --locked -- -D warnings` | now |
| Tests | `cargo test --workspace --locked` | now |
| PWA build | `cd crates/pumpen-web && trunk build --release --locked` | now |

The four Rust checks run in CI as the jobs `fmt`, `clippy`, `test` and `trunk-build`. The owner adds them to the required checks of the ruleset once they have run on a PR.

## 2. Code

- **Tests:** a bug fix adds a test that failed before the fix. A new domain rule in `pumpen-core` comes with unit tests. Refactors and small tweaks need no new tests.
- **Crate boundary** ([ADR 0001](adr/0001-rust-core-with-leptos-ui.md)): `crates/pumpen-core/Cargo.toml` lists no crate that touches the browser or the UI (`leptos`, `web-sys`, `js-sys`, `wasm-bindgen`, `gloo-*`). `pumpen-web` depends on `pumpen-core`, never the reverse. `crates/pumpen-ui/Cargo.toml` lists neither `pumpen-core` nor `pumpen-web`.
- **UI components** ([ADR 0010](adr/0010-generic-ui-components-in-pumpen-ui.md)): screens in `pumpen-web` use no HTML element tags in `view!`, only `pumpen-ui` components. `pumpen-ui` uses no domain words.
- **Gestures:** on the workout screen every move that changes data goes through the magic button or the avatar carousel with hold to confirm ([ADR 0009](adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md)). Every other screen uses the tap bar, and an action that deletes or overwrites data asks in a `Dialog` first ([ADR 0012](adr/0012-tap-bar-outside-the-workout.md)). No swipe handler exists outside `pumpen-ui`.
- **Rust only:** no JavaScript file or npm dependency beyond the [exceptions in ADR 0001](adr/0001-rust-core-with-leptos-ui.md#exceptions-to-rust-only). The service worker still has no imports and no domain logic.
- **Dependencies:** every new crate has its own ADR. Every new or changed dependency is pinned exactly ([ADR 0002](adr/0002-pin-dependencies-and-cache-in-ci.md)): a commit SHA for actions, `=x.y.z` for crates, exact versions for tools. The Leptos version stays pinned.

## 3. Data safety

All data lives only on the phone, so lost data can't be recovered. If a change alters how data is stored, the PR includes:

- a migration from the previous storage format,
- a test proving that data saved in the old format still loads,
- proof that export and import still work, including with export files from before the change.

## 4. Docs

Updated in the same PR when affected:

- **ADR** (from the [template](adr/0000-template.md)) for a new architecture decision, a new crate or a new exception to "Rust only"
- **[AGENTS.md](../AGENTS.md)** when a rule for agents changes: versions, commands or workflow
- **Task spec** in `docs/tasks/`: its "Deviations" section is filled in. The PR says `Closes #NNNN`, so merging it closes the task's issue.

## 5. Phone check

There is no automated UI test. The owner tries UI changes on an iPhone and an Android phone after deploy and reports problems as new tasks. The PR says what to try.
