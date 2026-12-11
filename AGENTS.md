# AGENTS.md

Instructions for AI agents working in this repository. This file grows as the architecture files are written.

## Pull requests

- Open every pull request **ready for review, never as a draft**. GitHub refuses auto-merge on drafts.
- Right after opening it, enable **squash auto-merge**. The PR then merges by itself once the required check `markdownlint` is green, and GitHub deletes the branch.
- Before pushing, run the same check locally: `npx --yes markdownlint-cli2@0.24.2 "**/*.md"`.
- Fill in the [PR template](.github/pull_request_template.md). If the PR finishes a task, complete the [Definition of Done](docs/definition-of-done.md) checklist; otherwise delete it.

## Dependencies

- Pin every dependency to an exact version ([ADR 0002](docs/adr/0002-pin-dependencies-and-cache-in-ci.md)). GitHub Actions use a full commit SHA plus a `# vX.Y.Z` comment, and only GitHub's own `actions/*` are allowed. Crates use `=x.y.z` with `Cargo.lock` committed, and cargo runs with `--locked` in CI. Tools and the toolchain use exact versions.
- Never enable auto-merge on Dependabot PRs. The owner merges them.
