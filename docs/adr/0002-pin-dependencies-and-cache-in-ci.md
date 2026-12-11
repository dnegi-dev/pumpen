# 0002 – Pin every dependency to an exact version and cache it in CI

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | — (build and supply-chain decision, no overview risk) |
| Quality goals | — (keeps CI fast and builds reproducible) |
| Supersedes | — |

## Context

PRs merge automatically as soon as the required checks are green ([AGENTS.md](../../AGENTS.md)), and most code is written by AI agents. A dependency that changes by itself would land on `main` without anyone noticing: a floating version, a moved tag, or a new toolchain on the CI runner.

The first workflow (`markdown-lint.yml`) uses floating references: `actions/checkout@v7`, `actions/setup-node@v7`, `node-version: lts/*`. Rust code will follow ([ADR 0001](0001-rust-core-with-leptos-ui.md)). It adds crates, the Rust toolchain, Trunk and the `wasm-bindgen` CLI, whose version must match the `wasm-bindgen` crate exactly. CI should stay fast even though Rust builds are slow.

## Decision drivers

1. **Reproducible:** the same commit builds the same way today and in a year.
2. **No silent changes:** every version change shows up as a diff in a PR.
3. **Fast CI:** downloads and compiled dependencies are reused between runs.
4. **Few outside parties** in the pipeline.
5. **Low upkeep:** updates arrive without anyone having to remember them.

## Options considered

### Option A – Exact pins everywhere, Dependabot update PRs, cache with `actions/cache`

- Good: nothing changes without a commit. Pins by commit SHA can't be moved by an action's owner.
- Good: Dependabot proposes updates, so pins don't go stale unnoticed.
- Good: `actions/cache` is GitHub's own action, so there is no third party in the pipeline.
- Bad: more version strings to maintain, and Dependabot PRs to merge by hand.
- Bad: `actions/cache` needs hand-written cache paths and keys. Rust-specific actions do some of that automatically.

### Option B – Version ranges and floating tags (current state of `markdown-lint.yml`)

- Good: no upkeep, and fixes arrive automatically.
- Bad: builds change without a commit. A broken or compromised release reaches `main` through auto-merge.

### Option C – Lockfile for Rust, major-version tags for actions

- Good: transitive crates are pinned, and action pins need little upkeep.
- Bad: action tags can be re-pointed. Upgrades of direct crates don't show up in `Cargo.toml`.

### Option D – Like A, but caching with a third-party action (e.g. `Swatinem/rust-cache`)

- Good: smarter Rust caching with less configuration.
- Bad: one more outside party with access to the CI run.

## Decision

We use **Option A**.

| What | How it is pinned |
| --- | --- |
| GitHub Actions | Full 40-character commit SHA, with the version as a trailing comment: `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1`. Only GitHub's own `actions/*` actions are allowed. |
| CI runner | A fixed OS image (`ubuntu-24.04`), not `ubuntu-latest` |
| Node.js (CI tooling only) | Exact version in `setup-node`, e.g. `26.15.0` |
| npm tools run via `npx` | Exact version, e.g. `markdownlint-cli2@0.24.2`, also in the commands in AGENTS.md |
| Rust toolchain | `rust-toolchain.toml` with an exact version (`channel = "1.NN.0"`), plus the `rustfmt` and `clippy` components and the `wasm32-unknown-unknown` target |
| Rust crates | Direct dependencies written as `=x.y.z` in `Cargo.toml`. `Cargo.lock` is committed. Every cargo command in CI runs with `--locked`. |
| Build tools (Trunk, `wasm-bindgen` CLI) | Exact versions. The `wasm-bindgen` CLI version equals the `wasm-bindgen` crate version in `Cargo.lock`. |

**Updates:** Dependabot opens weekly update PRs for GitHub Actions now, and for Cargo once the first `Cargo.toml` exists. Dependabot PRs **do not auto-merge**: the owner reviews and merges them. Versions Dependabot cannot see are updated by hand, deliberately, in their own PR: Node.js, `npx` tools, the Rust toolchain, Trunk.

**Caching** uses `actions/cache` with keys built only from pinned inputs, so a cache entry never mixes versions:

| Cache | Paths | Key built from |
| --- | --- | --- |
| npm (`npx` tools) | `~/.npm` | tool version + Node.js version |
| Cargo registry and build output | `~/.cargo/registry`, `~/.cargo/git`, `target/` | OS + hash of `rust-toolchain.toml` and `Cargo.lock` |
| Build tools | install directory of Trunk and `wasm-bindgen` | tool versions |

## Consequences

- Positive: a green run stays reproducible, and every change to the toolchain or a dependency is a reviewable diff.
- Positive: repeat CI runs reuse downloads and compiled crates instead of fetching and building them again.
- Negative: Dependabot PRs need the owner's manual merge. Versions Dependabot can't see go stale unless someone bumps them.
- Negative: exact `=` pins on direct crates can conflict when two crates need different versions of the same dependency. Resolving that is a deliberate upgrade PR.
- Follow-up:
  - Apply this ADR to `markdown-lint.yml` now: SHA pins, `ubuntu-24.04`, Node.js `26.15.0`, npm cache. Done in the PR that adds this ADR.
  - Add `.github/dependabot.yml` for GitHub Actions now. Done in the same PR.
  - In the first Rust PR, add `rust-toolchain.toml`, the Cargo entry in `dependabot.yml`, and the Cargo and tool caches.

## Enforcement

- **Automated:** from the first Rust PR on, `--locked` makes every cargo command in CI fail when `Cargo.lock` doesn't match `Cargo.toml`. A wrong or missing action SHA fails the workflow run.
- **Review:** a [Definition of Done](../definition-of-done.md) item checks that every new or changed dependency is pinned exactly: a SHA for actions, `=x.y.z` for crates, exact versions for tools.
- **Review:** the owner merges Dependabot PRs by hand. Agents never enable auto-merge on them.

## Sources

- <https://github.com/actions/checkout/releases/tag/v7.0.1> (accessed 2026-12-11): v7.0.1 is commit `3d3c42e5aac5ba805825da76410c181273ba90b1`
- <https://github.com/actions/setup-node/releases/tag/v7.2.0> (accessed 2026-12-11): v7.2.0 is commit `8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce`
- <https://github.com/actions/cache/releases> (accessed 2026-12-11): latest release v6.1.0 is commit `55cc8345863c7cc4c66a329aec7e433d2d1c52a9`
- <https://nodejs.org/dist/index.json> (accessed 2026-12-11): latest LTS is v26.15.0 ("Lithium", 2026-12-07)
- <https://docs.github.com/en/code-security/concepts/supply-chain-security/dependabot-version-updates> (accessed 2026-12-11): Dependabot checks an action's "version number or commit identifier" and opens an update PR. Whether it also updates the trailing version comment is not documented there.
