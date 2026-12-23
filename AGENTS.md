# AGENTS.md

Instructions for AI agents working in this repository. This file grows as the architecture files are written.

## Pull requests

- Open every pull request **ready for review, never as a draft**. GitHub refuses auto-merge on drafts.
- Right after opening it, enable **squash auto-merge**. The PR then merges by itself once the required check `markdownlint` is green, and GitHub deletes the branch.
- Before pushing, run the same checks locally: `npx --yes markdownlint-cli2@0.24.2 "**/*.md"` and, once Rust code changed, the Rust commands below.
- Fill in the [PR template](.github/pull_request_template.md). If the PR finishes a task, complete the [Definition of Done](docs/definition-of-done.md) checklist; otherwise delete it.

## Dependencies

- Pin every dependency to an exact version ([ADR 0002](docs/adr/0002-pin-dependencies-and-cache-in-ci.md)). GitHub Actions use a full commit SHA plus a `# vX.Y.Z` comment, and only GitHub's own `actions/*` are allowed. Crates use `=x.y.z` with `Cargo.lock` committed, and cargo runs with `--locked` in CI. Tools and the toolchain use exact versions.
- Never enable auto-merge on Dependabot PRs. The owner merges them.

## UI

- Every UI element is a generic component in `crates/pumpen-ui` ([ADR 0010](docs/adr/0010-generic-ui-components-in-pumpen-ui.md)). Screens in `pumpen-web` only combine components and use no HTML element tags in `view!`. If a component is missing, add it to `pumpen-ui` first, with no domain words in its name, props or text.
- **Being changed by [ADR 0013](docs/adr/0013-propose-first-and-one-tap-logging.md)** ([design](docs/tasks/0299-everyday-use-design.md)): a Today screen that proposes, a tab bar on the four root screens, one main button and one tap per set with Undo. Where it differs from the next point, ADR 0013 counts for the tasks #300 to #310 and everything after them. [ADR 0014](docs/adr/0014-remove-the-magic-button.md) removes the magic button (#325); build nothing new for it.
- Gestures: the workout screen uses the magic button by default and follows [ADR 0009](docs/adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) (magic button, held moves to confirm, no swipe within 48 CSS px of the left or right edge). Every other screen follows [ADR 0012](docs/adr/0012-tap-bar-outside-the-workout.md): a bottom bar with Back and Next, plain taps, by default; the owner can choose the magic button instead (held or instant) in Settings, driven by the same `use_bar`/`use_next` registration; the Navigation setting applies in the workout too, where the bar adds a Start/Stop set button. In every style a `Dialog` asks before an action deletes or overwrites data.

## Tasks

- Work is planned as tasks: a GitHub issue plus a spec from the [task template](docs/tasks/TEMPLATE.md), numbered after the issue (`docs/tasks/0012-…md` for issue #12).
- When the owner gives an idea, draft the issue and the spec. The spec PR may auto-merge.
- Implement only issues that carry the label `ready`. The owner sets it.
- One task = one PR. The PR says `Closes #NNNN` and fills in the spec's "Deviations" section.
- Tasks for a release are mapped in [docs/tasks/v0.1-plan.md](docs/tasks/v0.1-plan.md): waves, dependencies and the rules for working in parallel. Start a task only when everything it depends on is merged.
- **Token efficiency is the goal of parallel work**, not only speed. Tasks that touch the same files go to one worker, one after another (one PR each, the next starts after the previous merged), instead of to several workers that conflict. A worker reads only the files its spec names, runs the full checks once before each push, and uses the cheapest model that can do the task (Haiku for trivial changes, Sonnet otherwise). Split across workers only when the tasks share no files.

## Rust

- The toolchain is pinned in `rust-toolchain.toml`. Run these before pushing a PR with Rust changes (CI runs the same jobs: `fmt`, `clippy`, `test`, `trunk-build`):

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

- Trunk must run inside the app crate, because it finds the root package from the working directory: `cd crates/pumpen-web && trunk build --release --locked`. Trunk 0.22.2 is pinned in `.github/workflows/rust.yml`.
- **Styling stays in Rust.** CSS is not a file ([ADR 0001](docs/adr/0001-rust-core-with-leptos-ui.md)). Each `pumpen-ui` module exports `pub const CSS: &str`, and `crates/pumpen-ui/src/style.rs` joins them.
- **Parallel work:** one task owns its files only. Do not edit another task's file, a crate's `lib.rs`, or `style.rs`. Dependencies are declared up front; if you add one, pin it exactly and keep the list sorted. On a `Cargo.lock` conflict take `main`'s file and run `cargo check --workspace` (never `cargo update`). Details: [docs/tasks/v0.1-plan.md](docs/tasks/v0.1-plan.md).
- **One build directory for all worktrees.** Before building in a worktree run `export CARGO_TARGET_DIR=/home/user/cargo-target` (an environment variable, never a `.cargo/config.toml`). Each worktree otherwise builds its own `target/` of 2-4 GB and fills the disk. Cargo locks the shared directory, so parallel builds wait for each other.
