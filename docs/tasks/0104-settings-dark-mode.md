# 0104 – Settings: dark mode Auto, On or Off

| Field | Value |
| --- | --- |
| Issue | #104 |
| Related | [#73](0073-ui-design-tokens-and-theme.md), [#93](0093-settings-screen.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

The user chooses how the app looks: follow the phone (Auto), always dark, or always light.

## Context

- **Release:** wave 11 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#93](0093-settings-screen.md) (Settings screen), merged.
- Today the theme follows `prefers-color-scheme` only: dark tokens in `:root`, a light palette inside `@media (prefers-color-scheme: light)` in `pumpen-ui/src/layout.rs`, plus two `theme-color` meta tags in `index.html`.
- The choice is phone-wide, not per person, so it lives in the one `AppSettings` record in `pumpen-core/src/logging.rs` (new field with `#[serde(default)]`, so old records and backups still load).
- **Several tasks add a field to `AppSettings` and a section to `settings.rs`** ([#105](0105-settings-ui-scale.md), [#107](0107-settings-navigation-style.md), [#106](0106-screen-slide-transition.md)). On a conflict in those two files merge `main` and keep both sides.

## Contract

- `pumpen-core`: `enum ColorMode { Auto, Dark, Light }` with `Default = Auto`, serde as lowercase strings, and `AppSettings.color_mode`.
- `pumpen-ui`: the palette is chosen by an attribute on the root element (`data-theme="dark"` or `"light"`; absent means Auto). The light palette must exist once in the CSS, not twice: Auto uses the media query, the attribute overrides it. A `set_color_mode` function (in `layout.rs` or a new small module, generic, no domain words) sets or removes the attribute and updates both `theme-color` meta tags to the chosen scheme.
- `settings.rs`: a section "Appearance" with a three-way choice (Auto, Dark, Light), applied at once and saved at once. The saved choice is applied at start, before the first screen is shown, so there is no flash of the wrong theme.

## Acceptance criteria

1. **Given** Auto, **when** the phone switches between dark and light, **then** the app follows. Check: phone
2. **Given** Dark or Light, **when** the phone is in the other mode, **then** the app keeps the chosen look. Check: phone
3. **Given** a saved choice, **when** the app starts, **then** the right theme shows from the first frame. Check: phone
4. **Given** an old `AppSettings` record without the field, **when** loaded, **then** it reads as Auto. Check: test
5. **Given** the CSS, **when** searched for color literals outside `:root` and the two palettes, **then** none are found (the existing test stays green). Check: test
6. **Given** the status bar color, **when** the mode changes, **then** `theme-color` follows the chosen scheme. Check: phone

## Out of scope

- A per-person theme, accent color choices and scheduled dark mode.

## Deviations

none
