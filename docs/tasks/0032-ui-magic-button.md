# 0032 – MagicButton component: four-direction drag, hold ring, legend

| Field | Value |
| --- | --- |
| Issue | #32 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

A floating round button that is dragged in four directions, shows a legend when pressed, and only acts after the drag is held at the end until its ring is full.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md), [#20](./0020-ui-gesture-engine.md). Start only when these are merged.
- **Files you own:** `pumpen-ui/src/magic_button.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), "The magic button" and "Hold to confirm". The component is generic: it gets a list of moves and reports a confirmed direction. That left is the back move is a rule of the screens, not of this component.
- All drag rules come from `gesture.rs` (`DragState`). The component only translates pointer events, animates, and draws.
- Feedback is visual only: no vibration. The button sits at the bottom center above `env(safe-area-inset-bottom)`, away from both edges, and is at least 64 CSS px wide.
- Use pointer events with `setPointerCapture`, `touch-action: none` and `pointercancel` handling so iOS does not scroll or select while dragging.

## Contract

- `MagicButton(moves: Signal<Vec<MoveSpec>>, hold_ms: Signal<u32>, on_move: Callback<Direction>)` with `MoveSpec { direction: Direction, label: String }` (`Direction` from `gesture.rs`).
- Only directions in `moves` move the button. Pressing and releasing without a drag toggles the legend, and the legend is also shown while the button is pressed. The legend lists each allowed direction with its label, placed on that side of the button.
- While the finger is at the end of an allowed direction, a ring (SVG) around the button fills over `hold_ms`. The button follows the finger within its travel limit and snaps back with a short CSS transition unless the move was confirmed. `on_move` is called once, on lift, after the ring was full.

## Acceptance criteria

1. **Given** a button with moves right and left, **when** dragged up, **then** it does not move and no ring starts. Check: phone
2. **Given** a drag to the right end held for the full time, then lifted, **when** released, **then** `on_move(Right)` is called once. Check: phone
3. **Given** a drag held for half the time, or dragged back to the middle, **when** released, **then** `on_move` is not called and the button snaps back. Check: phone
4. **Given** the button is pressed and released with no drag, **when** released, **then** the legend shows each direction's label, and a second tap hides it. Check: phone
5. **Given** a touch that starts within 48 px of the screen edge, **when** it begins, **then** it is ignored. Check: phone
6. **Given** an iPhone, **when** the button is dragged, **then** the page does not scroll, text is not selected and the system back swipe from the edge is not blocked. Check: phone
7. **Given** `hold_ms` changes while mounted, **when** the next drag runs, **then** the new time is used. Check: phone

## Out of scope

- What each direction does (screens).
- Haptics, sound.
- History entries and system back (shell task).

## Deviations

- Added the `Performance` feature to `web-sys` in `crates/pumpen-ui/Cargo.toml` (for `performance.now()`, the clock of the hold ring). No new crate.
- The legend is toggled by a release that moved at most 10 CSS px; a longer movement in a disallowed direction neither moves the button nor toggles the legend.
- `pointerdown` inside the 48 px edge guard is ignored without `preventDefault`, so the system keeps the gesture.
- Checked in headless Chromium with emulated touch (criteria 1 to 5 and 7), not on a real iPhone; criterion 6 is left to the phone check.
