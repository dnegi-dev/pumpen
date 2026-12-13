# 0089 – Font: a Helvetica-like system font stack

| Field | Value |
| --- | --- |
| Issue | #89 |
| Related | [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [#73](0073-ui-design-tokens-and-theme.md) |

## Goal

All text in the app looks like Helvetica, on every phone, without downloading a font.

## Context

- **Release:** wave 8 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Files you own:** `crates/pumpen-ui/src/layout.rs` (the `--pu-font` token only) and, if a module hard-codes a font, that module's CSS line. Edit nothing else.
- Today `--pu-font` is `system-ui, -apple-system, "Segoe UI", Roboto, sans-serif`.
- No web font, no new request, no dependency: the service worker and offline use stay as they are.

## Contract

- `--pu-font` becomes a Helvetica-like stack: `"Helvetica Neue", Helvetica, Arial, "Liberation Sans", "Nimbus Sans", sans-serif`. iOS and macOS have Helvetica; Android has no Helvetica, so it falls back to Arial or Liberation Sans, which are metric-compatible.
- The `Code` text variant keeps its monospace stack.

## Acceptance criteria

1. **Given** any screen on iOS, **when** it is shown, **then** the text is Helvetica. Check: phone
2. **Given** any screen on Android, **when** it is shown, **then** the text is a Helvetica-like sans serif and nothing overflows or wraps worse than before. Check: phone
3. **Given** the CSS, **when** searched for `font-family`, **then** only `var(--pu-font)` and the code stack are used. Check: test (the existing token test, extended)
4. **Given** `trunk build --release`, **when** it runs, **then** the wasm size does not grow. Check: test (CI)

## Out of scope

- A bundled web font and a font setting.

## Deviations

- The font check is a new test, `font_family_is_only_the_token_or_the_code_stack` in `layout.rs`, instead of an extension of the colour test. It reads the whole stylesheet from `style::stylesheet()`, so every module is covered. It accepts `var(--pu-font)` and `var(--pu-mono)` (the code stack) as the only `font-family` values, and `font: inherit` as the only `font` shorthand.
- No module hard-codes a font, so no module CSS line changed.
