# 0076 – Cards, empty states and polished inputs

| Field | Value |
| --- | --- |
| Issue | #76 |
| Related | [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) |

## Goal

Content is grouped into clear cards, empty lists say what to do next instead of showing nothing, and form controls look finished and are easy to use with one thumb.

## Context

- **Release:** v0.1, wave 7 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#73](./0073-ui-design-tokens-and-theme.md). Runs in parallel with [#74](./0074-ui-motion.md) and [#75](./0075-ui-icons-and-tile-home.md).
- **Files you own:** a new `pumpen-ui/src/card.rs` (add `pub mod card;` to `lib.rs` and one line to `style.rs`; these are the only edits allowed there) and, for restyling only, the CSS constants of `pumpen-ui/src/input.rs` and `pumpen-ui/src/wizard.rs`. Props may be added to input components only with defaults, so existing screens keep compiling. Edit no screen file.
- [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md): no domain words in names, props or text.
- Several screens show a bare heading or a blank area when a list is empty (plans, machines, people). Value fields, toggles, chips and the file input are functional but visually plain.
- Tap targets stay at least 48 CSS px, and the 48 px edge guard of [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) is unchanged.

## Contract

- `Card` (surface with radius, border and a soft shadow; optional title; optional `on_press` for a tappable card) and `Section` (a heading with the cards under it).
- `EmptyState` (a short title, a sentence and an optional action button with `on_action`), with no built-in domain text.
- Input polish through CSS and optional props: clearer focus ring and error text, a visible label above each field, a larger toggle, selected chips and swatches that read clearly in both themes, the value field's step buttons as round targets, and a stepper layout that never wraps awkwardly at 320 px width.

## Acceptance criteria

1. **Given** a screen that groups content in `Card` and `Section`, **when** shown in both themes, **then** the cards are visibly separate from the page and keep their text readable. Check: phone
2. **Given** a tappable `Card`, **when** pressed, **then** it reacts and calls `on_press`; **given** no `on_press`, **then** it is not focusable. Check: phone
3. **Given** `EmptyState`, **when** it has an action, **then** the button is at least 48 px high and calls `on_action`. Check: phone
4. **Given** an input in error, **when** shown, **then** the message appears next to the field and is not only a color change. Check: phone
5. **Given** a 320 px wide viewport, **when** the value field, toggles and chips are shown, **then** nothing is cut off or overlaps. Check: phone
6. **Given** the existing screens, **when** they are built with the new version, **then** they compile unchanged. Check: test (CI)
7. **Given** `pumpen-ui`, **when** `card.rs` is searched for domain words, **then** none are found. Check: review
8. **Given** `cargo clippy` and `trunk build --release`, **when** they run, **then** they pass with 0 warnings and the wasm size grows by no more than 8 kB. Check: test (CI)

## Out of scope

- Using `Card`, `Section` and `EmptyState` in the screens (a follow-up task per screen; the owner decides which).
- New gestures and any change to hold timing.

## Deviations

- `TextField` and `ValueField` got an optional `error` prop (default empty); `ValueField` also got an optional `label`. Both default to the old output, so existing screens compile unchanged. `Choice` and `ColorChoice` got no label prop.
- `ValueField` is now wrapped in a `pu-field` container so the label and error fit around it.
- The wizard dots restyle goes slightly beyond colors: the current dot is a short pill. No behaviour changed.
- `layout.rs` is not edited, so its test that checks hard-coded colors does not cover `card::CSS`. `card.rs` uses tokens only.
- Not run on a real phone; checked in headless Chromium at 390 and 320 px, light and dark.
