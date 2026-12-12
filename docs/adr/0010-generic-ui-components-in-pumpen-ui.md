# 0010 – Every UI element is a generic component in a `pumpen-ui` crate

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-12 |
| Deciders | dnegi-dev |
| Resolves | — (owner's rule from the R6/R8 quiz, 2026-12-12) |
| Quality goals | 2 and 3 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — (adds a third crate to the workspace of [ADR 0001](0001-rust-core-with-leptos-ui.md)) |

## Context

The owner's rule: every UI element is a generic, reusable component. No UI element is built directly into a screen; screens only combine components.

The workspace has two crates so far ([ADR 0001](0001-rust-core-with-leptos-ui.md)): `pumpen-core` for the domain and `pumpen-web` for the Leptos UI and browser adapters. The same controls appear on many screens: the magic button, the avatar carousel, value fields and the wizard ([ADR 0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md)). Every new crate needs its own ADR ([Definition of Done](../definition-of-done.md), section 2).

## Decision drivers

1. The owner's rule: no UI element is built directly into a screen
2. The same look and gesture behaviour on every screen (quality goals 2 and 3)
3. Enforced by the compiler where possible
4. Domain logic stays out of the UI ([ADR 0001](0001-rust-core-with-leptos-ui.md))

## Options considered

### Option A – Own crate `pumpen-ui`

- Good: the compiler stops a component from using domain types, because `pumpen-ui` doesn't depend on `pumpen-core`.
- Good: components can be built and tested on their own.
- Bad: one more crate to build and keep pinned.

### Option B – A components folder in `pumpen-web`

- Good: simpler, with no new crate.
- Bad: a component can import domain types without anyone noticing. The rule rests on review alone.

### Option C – An existing Leptos component library

- Good: many components ready to use.
- Bad: its components aren't built for swipe-and-hold, it adds a dependency that needs its own ADR and pin, and it may lag behind Leptos versions.

## Decision

We use **option A** because it is the only one where the compiler enforces the rule's core: components can't know about the domain. B loses on driver 3, C on drivers 2 and 4.

```text
crates/
  pumpen-core/  domain model, use cases and ports; pure Rust (unchanged)
  pumpen-ui/    generic Leptos components; no domain words
  pumpen-web/   screens and browser adapters; combines pumpen-ui components
```

- `pumpen-ui` depends on `leptos`, and on `web-sys` where a component needs it. It never depends on `pumpen-core` or `pumpen-web`.
- `pumpen-web` depends on `pumpen-ui` and `pumpen-core`.
- **Generic:** a component's name, props and built-in text use no domain words: `Carousel`, `MagicButton`, `ValueField`, `Avatar`, `Wizard`, not `PersonCarousel`. Content comes in through props, children and closures.
- **Screens only combine:** a screen in `pumpen-web` puts no HTML element tags (`<div>`, `<button>`, `<input>`, …) in its `view!`. It uses only `pumpen-ui` components. If one is missing, it is added to `pumpen-ui` first, generically.
- **Gesture logic** such as the direction, distance and hold timing of a drag is plain Rust in `pumpen-ui`, tested with `cargo test` without a browser.

## Consequences

- Positive: the magic button, the carousel and every other control look and behave the same on every screen.
- Positive: the compiler keeps domain logic out of the components.
- Negative: a component must exist before a screen can use it, so the first screens take longer.
- Negative: generic props are more abstract than code written for one screen.
- Follow-up:
  - Styling: ADR 0001's exceptions to "Rust only" list no CSS file. The first `pumpen-ui` task decides between styles set from Rust and a CSS file. A CSS file needs a new ADR.
  - `AGENTS.md` and the Definition of Done carry the rule.

## Enforcement

- **Compiler:** `crates/pumpen-ui/Cargo.toml` lists neither `pumpen-core` nor `pumpen-web`.
- **Review:** a [Definition of Done](../definition-of-done.md) item checks that:
  - screens in `pumpen-web` use no HTML element tags in `view!`;
  - `pumpen-ui` uses no domain words.
- No automated architecture test, matching the owner's choice in [ADR 0001](0001-rust-core-with-leptos-ui.md).
