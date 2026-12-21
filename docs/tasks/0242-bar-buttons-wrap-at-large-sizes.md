# 0242 – Bottom bar buttons stay readable at large UI sizes

| Field | Value |
| --- | --- |
| Issue | #242 |
| Related | [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0221](0221-backup-reminder-and-font-sizes.md), [0222](0222-scroll-hint-and-full-screen.md) |

## Goal

At every UI size up to 200 % the labels of the bottom bar buttons (Back, Next, Start set, Finish workout, and the like) can be read in full on a 390 px wide screen, and each button can still be tapped.

## Context

- `BottomBar` in `crates/pumpen-ui/src/bottom_bar.rs` lays its slots out in one row. Each slot is `flex: 1 1 0; min-width: 0`, and the button inside is `width: 100%` with `min-height: 3.5rem`.
- `.pu-button` in `crates/pumpen-ui/src/text.rs` has a fixed padding of `var(--pu-pad)` on both sides and no rule for long labels. At 200 % the font and the padding grow, three slots share 390 px, and the label is cut off.
- The worker of #222 saw this at 200 % (Back, Start set, Next exercise, Start workout). The bar can hold up to three slots (`use_bar_with_middle`).
- Styling stays in Rust: change the `CSS` of `bottom_bar.rs` only. No domain words in `pumpen-ui` (ADR 0010). Do not edit `lib.rs` or `style.rs`.

## Acceptance criteria

1. **Given** the UI size is 200 % and the bar has two buttons on a 390 px screen, **when** a label is longer than the button is wide, **then** the label wraps to a second line inside the button and is fully visible. Check: phone, and a browser check at 390 px.
2. **Given** the UI size is 200 % and the bar has three buttons (Back, middle, Next), **when** the labels do not fit in one row, **then** the buttons are stacked or the row wraps so that every label is fully visible and no button is narrower than the touch size. Check: browser check at 390 px.
3. **Given** a bar that wraps or stacks, **when** the page content is shown, **then** nothing is covered by the bar: the bottom reserve of the page follows the real height of the bar. Check: browser check, last row of a scrolling page reachable at 200 %.
4. **Given** the UI size is 100 % or smaller, **when** the bar is shown, **then** it looks and behaves as before (one row, one line per label). Check: browser check at 50 %, 100 %.
5. **Given** any bar style, **when** the safe area bottom inset is present, **then** the bar still respects it. Check: the existing CSS test for `safe-area-inset-bottom` still passes.
6. The CSS test of `bottom_bar.rs` covers the new rule (wrap or stack), as the existing tests do for other rules. Check: test.

## Out of scope

- A new setting, or a change to any other component.
- The magic button styles (held and instant).
- Moving the bar to another place on the screen.

## Deviations

- Criterion 3 needed more than CSS: `--pu-bar-reserve` was a fixed `calc`, so a wrapped bar would cover content. `BottomBar` now watches its own height with a `ResizeObserver` and sets `--pu-bar-reserve` on the root element, and removes it when the bar goes away. No change to `layout.rs`, `lib.rs` or `style.rs`.
- Criterion 1 says a label wraps inside the button; where two buttons cannot share a row at 200 % (basis 5.5rem each) they are stacked instead, full width, and the label then wraps inside the wide button.
- The bar button gets a smaller side padding (0.5rem) and 0.25rem top and bottom padding so a two-line label is not cut mid-word and does not touch the edge. At 100 % a three-button bar with a two-line label is 8 px taller than before.
