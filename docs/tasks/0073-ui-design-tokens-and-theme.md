# 0073 – Modern look: design tokens, type scale, light and dark theme, space above the magic button

| Field | Value |
| --- | --- |
| Issue | #73 |
| Related | [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

Every screen looks calmer and more modern without changing what it does: one consistent set of colors, sizes, shadows and type, a light theme next to the dark one, and no content hidden behind the magic button.

## Context

- **Release:** v0.1, wave 6 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#43](./0043-screen-workout.md), [#44](./0044-screen-plan-wizard.md) and [#45](./0045-screen-backup-and-restore.md), so the final screens exist when the look is judged. Runs in parallel with [#72](./0072-cleanup-after-v0.1-screens.md): the two share no file.
- **Files you own:** `pumpen-ui/src/layout.rs` (the one `:root` block and `Page`), `pumpen-ui/src/text.rs`, `pumpen-ui/src/feedback.rs`, `pumpen-ui/src/input.rs`, `pumpen-ui/src/wizard.rs`, `pumpen-ui/src/magic_button.rs`, `pumpen-ui/src/carousel.rs`, `pumpen-ui/src/avatar.rs` (CSS constants only unless a prop is needed), and `pumpen-web/index.html` (`theme-color`). Edit no screen and no other task's file.
- Today the dark palette is `--pu-bg #14161c`, `--pu-surface #222631`, `--pu-primary #3366ff` with flat cards and one radius. The owner's phone shows a plain dark page with flat list rows and a blue button; it works but looks unfinished.
- Styling stays in Rust: every module exports `CSS`, `style.rs` joins them ([ADR 0001](../adr/0001-rust-core-with-leptos-ui.md)). Colors and sizes come from variables in the single `:root` block.
- The magic button is `position: fixed` about 64 px above the bottom edge and overlaps the end of a scrolled page. #41 saw this in a screenshot.
- No new dependency and no web font: the type uses the system font stack, so the app stays small and offline.

## Contract

- **Tokens** in `:root`: a surface scale (`--pu-bg`, `--pu-surface`, `--pu-surface-raised`, `--pu-border`), text colors (`--pu-fg`, `--pu-muted`), an accent and a danger color with matching foregrounds, a radius scale (`--pu-radius-s`, `-m`, `-l`), a shadow scale (`--pu-shadow-1`, `-2`), a spacing scale, a type scale (`--pu-text-*` for caption, body, large, display) with line heights, and the touch size (48 px stays).
- **Type:** system font stack (`system-ui, -apple-system, "Segoe UI", Roboto, sans-serif`), a clear weight step between `Heading` and `Text`, and `font-variant-numeric: tabular-nums` where numbers change (value fields, weights, counters).
- **Themes:** the dark palette stays the default. A light palette is applied with `prefers-color-scheme: light`. `color-scheme` is set so form controls follow. `theme-color` in `index.html` has one entry per scheme (`media` attribute).
- **Text variant:** `TextVariant::Code` (monospace) for text such as the raw QR text that #41 shows without one.
- **Button variants:** `Primary`, `Tonal` (tinted, lower emphasis), `Plain` and `Danger`. Existing screens keep compiling with `Primary` and `Plain`.
- **Space above the magic button:** `Page` reserves bottom space equal to the magic button's footprint plus the safe area, so the last line of a scrolled page can be scrolled clear of the button.

## Acceptance criteria

1. **Given** the app in the phone's dark mode, **when** any screen is shown, **then** surfaces, borders, text and the accent come from the tokens and look consistent between screens. Check: phone
2. **Given** the phone is switched to light mode, **when** the app is opened, **then** it uses the light palette, text keeps a contrast of at least 4.5:1 against its background, and the status bar color matches. Check: phone
3. **Given** a long scrolled page (the machine screen), **when** scrolled to the end, **then** the last line can be moved clear of the magic button. Check: phone
4. **Given** value fields and weight lists, **when** a number changes, **then** the digits do not shift sideways. Check: phone
5. **Given** `TextVariant::Code` and `ButtonVariant::{Tonal, Danger}`, **when** they are used in a screen, **then** they render; the existing screens still compile unchanged. Check: test (CI build) and phone
6. **Given** the stylesheet, **when** it is searched for hard-coded colors outside the `:root` blocks, **then** none remain except inside gradients and shadows that are built from tokens. Check: review
7. **Given** `cargo clippy` and `trunk build --release`, **when** they run, **then** they pass with 0 warnings and the wasm size grows by no more than 10 kB. Check: test (CI)
8. **Given** the gestures of [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), **when** the look changes, **then** hit areas, the 48 px edge guard and the hold behaviour are unchanged. Check: phone

## Out of scope

- Icons, cards and empty states ([#75](./0075-ui-icons-and-tile-home.md), [#76](./0076-ui-cards-empty-states-inputs.md)) and motion ([#74](./0074-ui-motion.md)).
- A theme switch in the app. The phone's setting decides.
- A custom font.

## Deviations

- **Space above the magic button only on scrolling pages.** `Page` reserves `--pu-magic-reserve` (152 px, the button's 64 px offset plus its 88 px height, plus the bottom safe area) when `scroll` is set. The non-scrolling `Page` (the workout screen) is laid out around the button and keeps its size.
- **Old variable names stay as aliases.** `--pu-primary`, `--pu-primary-fg`, `--pu-radius` and `--pu-text` still resolve (to the accent, the accent foreground, the medium radius and the body size), so nothing that reads them breaks.
- **`camera.rs` is not touched.** Its `background: #000` for the video stays hard-coded; it is not a file this task owns.
- **Manifest colors not changed.** `manifest.webmanifest` still says `#111827` for `theme_color` and `background_color`; it is not a file this task owns and it has one value, not one per scheme.
- **Dark accent is `#3566f0`** (white text 4.87:1), a little darker than the old `#3366ff`, to keep 4.5:1 for button text.
- **Checked on a desktop headless Chromium at 390x844, not on a phone.** wasm size: 1216675 B on `main`, 1220280 B here (+3605 B, limit 10 kB).
