# 0021 – Generic layout, text and feedback components in pumpen-ui

| Field | Value |
| --- | --- |
| Issue | #21 |
| Related | [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) |

## Goal

Screens can be written without a single HTML tag, because every basic element exists as a generic `pumpen-ui` component.

## Context

- **Release:** v0.1, wave 1 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md). Start only when these are merged.
- **Files you own:** `pumpen-ui/src/layout.rs`, `pumpen-ui/src/text.rs`, `pumpen-ui/src/feedback.rs`, `pumpen-ui/src/style.rs` (only to wire `Styles`). Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md): screens in `pumpen-web` use only `pumpen-ui` components in `view!`. Component names, props and built-in text carry no domain words. Content comes in through props, children and closures.
- The app is used one-handed with sweaty fingers: tap targets are at least 48 CSS px, text is large, and the page never scrolls on the workout screen ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): the root has `overscroll-behavior: none`).
- Styling is Rust: each component module exports `CSS`, `style.rs` concatenates them, and a `Styles` component injects the result once. Class names start with `pu-`. Colors and sizes come from CSS variables defined in one `:root` block in `layout.rs`.
- Other UI tasks (inputs, magic button, carousel) run in parallel. They may use the components below once this task is merged, and add their own in their own files.

## Components

- `Styles` (injects the stylesheet once), `Page` (safe-area padding with `env(safe-area-inset-*)`, `overscroll-behavior: none`, option `scroll: bool`), `Stack` and `Row` (gap, align, justify), `Spacer`, `Tint` (fills the screen background with a color prop such as `#3366ff`, with a smooth change), `Image` (src, alt, size, round).
- `Heading`, `Text` (variants: body, caption, large), `Button` (label, `on_press`, disabled, variant primary or plain, min height 48 px), `List` and `ListItem` (tappable row with a title, an optional subtitle and an optional trailing child).
- `Banner` (message with an optional action label and `on_action`), `Dialog` (title, children, a list of action buttons, blocks the page behind it), `Toast`-free: no auto-hiding messages.

## Acceptance criteria

1. **Given** a screen written only with these components, **when** it is built, **then** it needs no HTML tag in its `view!`. Check: phone
2. **Given** an iPhone with a notch and home bar, **when** `Page` is shown, **then** content stays inside the safe areas, and the page does not rubber-band. Check: phone
3. **Given** `Button`, `ListItem` and `Dialog` actions, **when** measured, **then** each target is at least 48 CSS px high. Check: phone
4. **Given** `Tint` with a new color, **when** the prop changes, **then** the background changes smoothly. Check: phone
5. **Given** `pumpen-ui/Cargo.toml`, **when** it is read, **then** it lists neither `pumpen-core` nor `pumpen-web`, and no component name or prop contains a domain word (person, workout, machine, set, exercise, gym, plan). Check: review
6. **Given** `cargo clippy` and `trunk build --release`, **when** they run, **then** they pass with 0 warnings. Check: test (CI)

## Out of scope

- Inputs, wizard, magic button, carousel and avatar (own tasks).
- Dark/light theming beyond one dark palette.
- Animations other than the `Tint` change.

## Deviations

- The test in `style.rs` that asserted an empty stylesheet is no longer true once CSS exists. It is replaced by a test that checks the stylesheet is non-empty and contains the component classes. No test was removed or skipped.
- Props not named in the spec: enums `Gap`, `Align`, `Justify`, `TextVariant` and `ButtonVariant` (with defaults), `Heading` takes `level` (default 2), `Image` takes `size` in CSS px (default 96), and `DialogAction` carries label, variant and handler.
- `Button` and `ListItem` take a required `on_press` callback, not an optional one, because a tappable control without an action has no use.
- `ListItem` shows its optional children after the tap area, not inside the button, so the children may hold their own buttons (a button inside a button is invalid HTML).
- `Dialog` has no open prop: the caller renders it inside a `Show`.
- **Phone checks not done.** Criteria 1 to 4 were not tried on an iPhone or an Android phone; no device was available to the agent. The 48 px target size is set in CSS (`--pu-touch`), not measured on a device.
