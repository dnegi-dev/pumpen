# 0105 – Settings: scale of the whole UI

| Field | Value |
| --- | --- |
| Issue | #105 |
| Related | [#73](0073-ui-design-tokens-and-theme.md), [#93](0093-settings-screen.md), [#104](0104-settings-dark-mode.md) |

## Goal

The user makes everything in the app larger or smaller (text, buttons, spacing) with one setting, for example for sweaty fingers or a small phone.

## Context

- **Release:** wave 11 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#93](0093-settings-screen.md), merged. Same `AppSettings` and `settings.rs` merge rule as in [#104](0104-settings-dark-mode.md).
- The choice is phone-wide: a field in `AppSettings` (`#[serde(default)]`).
- The design tokens use CSS lengths. Before choosing a mechanism, check which units the CSS uses: if sizes are `px`, a single root factor does not scale them. Pick the simplest mechanism that scales text, controls and spacing together (for example `rem` units behind a root `font-size`, or a `--pu-scale` factor in the tokens). Do not use browser `zoom` or a viewport trick that breaks the 48 CSS px edge rule of the workout gestures or changes the viewport meta tag.

## Contract

- `pumpen-core`: `UiScale` with a fixed list of steps (85 %, 100 %, 115 %, 130 %, 150 %), `Default = 100 %`, `AppSettings.ui_scale`, and tested helpers (`steps`, `percent`, `clamped`).
- `pumpen-ui`: `set_ui_scale(percent)` applies the factor at the root; all component CSS follows it. Hit targets keep at least 48 CSS px at 100 % and grow with the scale.
- `settings.rs`: a section "Size" with the steps as a choice and a live preview (the screen itself changes). Applied at start before the first screen is shown.
- The bottom bar, dialogs, the magic button and the carousel scale too and stay fully on screen at 150 % on a 360 px wide phone.

## Acceptance criteria

1. **Given** a step is chosen, **when** the screen is shown, **then** text, buttons and spacing change together. Check: phone
2. **Given** 150 % on a 360 px wide phone, **when** each screen is opened, **then** nothing is cut off horizontally and every action is reachable (scrolling is allowed). Check: phone
3. **Given** the workout screen at any step, **when** used, **then** the magic button, the carousel and the 48 px edge guard work as before. Check: phone
4. **Given** an old `AppSettings` record without the field, **when** loaded, **then** it reads as 100 %. Check: test
5. **Given** the saved step, **when** the app starts, **then** it is applied from the first frame. Check: phone

## Out of scope

- Separate text and control scales, pinch zoom and OS-level font size detection.

## Deviations

- **Mechanism:** the CSS used `px` for almost every size and `rem` only for text. All layout sizes of `pumpen-ui` (tokens, controls, magic button, carousel, icons, avatars, toggle, bar) are now `rem` (px / 16, so 100 % is unchanged), and `set_ui_scale(percent)` sets the root `font-size` to that percentage. Hairlines, outlines, borders and shadows (1 to 3 px), the iOS-safe `max(16px, ...)` input font size, the slide keyframes and the gesture edge guard (48 CSS px in code) stay in `px` and do not scale.
- **First frame:** as in [#104](0104-settings-dark-mode.md), the value is mirrored in local storage (`pu-ui-scale`) and restored at the top of `main()`; the `AppSettings` record is re-applied once the database is open (inside `apply_saved_color_mode`, which now applies color mode and size).
- **Workout page scrolls:** `screens/workout.rs` uses `<Page scroll=true>` so every action stays reachable at 150 % on a small phone (it was clipped). The page can now also scroll a little at 100 %.
- **`UiScale` is a number:** `UiScale(u16)` serializes as the plain percent (`"ui_scale": 130`); `clamped` snaps to the nearest step. Extra files: `start.rs` (the one `AppSettings` literal), `pumpen-ui/Cargo.toml` (web-sys feature `CssStyleDeclaration`), two CSS tests (`min-height` in rem).
