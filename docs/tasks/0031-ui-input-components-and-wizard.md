# 0031 – Generic input components and the wizard step view in pumpen-ui

| Field | Value |
| --- | --- |
| Issue | #31 |
| Related | [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md) |

## Goal

Screens can collect text, step through a list of values with one swipe, toggle, choose and pick files using generic components, and wizards can show one step per screen with a progress indicator.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md), [#20](./0020-ui-gesture-engine.md). Start only when these are merged.
- **Files you own:** `pumpen-ui/src/input.rs`, `pumpen-ui/src/wizard.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md): no domain words in names, props or text. A `ValueField` knows only a list of labels and a selected index; the screen supplies weights, seat positions or letters.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) says reps, weight and settings are entered in the upper part of the screen, and the weight swipes to the next real weight in the machine's list ([ADR 0005](../adr/0005-weights-as-integer-grams.md)), a tap allows typing any value. It does not say whether stepping needs the hold to confirm. **This task assumes it does not**: stepping a value is data entry, the hold applies to the magic button's moves and the avatar carousel. Record this in "Deviations" so the owner can overrule it.
- Gesture rules (edge guard 48 px, dominant axis) come from the gesture engine in `pumpen-ui/src/gesture.rs`. Use `classify_swipe` and its config; do not write new gesture math.
- Components own their CSS in their own module (`CSS` const) with `pu-` class names.

## Components

- `TextField` (label, placeholder, value signal, `on_input`, `enterkeyhint`, `inputmode`).
- `ValueField` (labels: `Signal<Vec<String>>`, selected index signal, `on_change(index)`, optional `on_edit(text)` that fires when the user types a value after a tap): swipe up/down or the large − and + buttons step by one; at the ends the value stays. A value that is not in the list (typed) is displayed with a marker label supplied by the screen.
- `Toggle` (label, checked signal), `Choice` (labeled options, single select, chips), `ColorChoice` (list of `#rrggbb` swatches, selected signal).
- `FileInput` (a button that opens the file picker: `accept`, optional `capture`, `on_file(web_sys::File)`).
- `StepView` (progress dots for `count` and `index`, a title, children for the current step) used by the wizard screens. Moving between steps is done by the magic button, not by this component.

## Acceptance criteria

1. **Given** a `ValueField` with 5 labels at index 0, **when** swiped down or − pressed, **then** it stays at index 0; at the last index + and swipe up leave it. Check: phone
2. **Given** a `ValueField`, **when** swiped from within 48 px of the screen edge, **then** nothing happens. Check: phone
3. **Given** the user taps the `ValueField` value and types, **when** the text is submitted, **then** `on_edit` gets the text. Check: phone
4. **Given** `FileInput` with `capture="user"` on iOS and Android, **when** tapped, **then** the camera or gallery opens and `on_file` gets the file. Check: phone
5. **Given** `TextField` on iOS, **when** focused, **then** the keyboard opens and the page does not zoom. Check: phone
6. **Given** the crate `pumpen-ui`, **when** it is searched for domain words and for `pumpen_core`, **then** none found. Check: review
7. **Given** `cargo clippy` and `trunk build --release`, **when** they run, **then** 0 warnings. Check: test (CI)

## Out of scope

- Avatar, carousel and the magic button (own tasks).
- Wizard flow logic. Screens decide steps and the magic button moves them.
- Form validation messages: the screen passes text in.

## Deviations

- **Stepping needs no hold** (as the spec assumed): a `ValueField` swipe or − / + press changes the value at once. The owner may overrule this; the hold would then go into `ValueField` using the gesture engine's `DragState`.
- `ValueField.selected` is `Option<usize>`: `None` means a typed value that is not in the list, shown with `custom_label`. From `None`, swipe up or + goes to the first entry and swipe down or − to the last.
- A swipe up steps to the next entry, a swipe down to the previous one.
- `ValueField` also takes `inputmode` (keyboard of the typed value) and `decrease_label` / `increase_label` (accessible names of the buttons), all optional.
- `Choice` and `ValueField` use indexes; `ColorChoice` uses the `#rrggbb` string itself. `Toggle` and the chooser components take an `on_change` / `on_select` callback next to the signal, so the screen owns the state.
- `FileInput` takes a `label` for its button and renders a `<label>` styled as a button around a visually hidden file input, so iOS opens the picker without JavaScript.
- `StepView.count` is a plain number, `index` and `title` are signals.
- Added the web-sys feature `SubmitEvent` to `crates/pumpen-ui/Cargo.toml`.
- Checked in headless Chromium with touch emulation (not on a real phone, not on iOS): step by swipe and buttons, ends hold, horizontal and short swipes ignored, swipe starting 5 px from the edge ignored, tap opens the input with focus and `on_edit` gets the typed text, toggle, choice, color, file selection via `setInputFiles`, `capture`/`accept` attributes present. Not checked: the camera or gallery opening, the iOS keyboard and the no-zoom behavior (fonts are at least 16 px, but this is unverified on iOS).
