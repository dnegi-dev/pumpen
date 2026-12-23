# 0324 – Plans: drag exercises into another order

| Field | Value |
| --- | --- |
| Issue | #324 |
| Related | [0309](0309-plans-in-one-place.md), [0287](0287-swipe-a-row-to-delete.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

The order of the exercises in a plan can be changed directly in the list, in one movement.

## Context

The editor can already move an exercise, but only with "Move up" and "Move down" inside the sheet that opens on a tap, one place at a time. The owner did not find it. `plan::move_step(plan, from, to, clock)` exists and is tested.

## Design

```text
┌──────────────────────────────────┐
│ Leg press       3 × 10 · 80 kg ≡ │
│ Chest press     3 × 10 · 45 kg ≡ │
│ Seated row      3 × 10 · 50 kg ≡ │
└──────────────────────────────────┘
 Drag ≡ to change the order. Tap an exercise to set its targets.
```

- **Handle:** every row of the plan editor has a handle at its right end, in place of the arrow, when there are 2 or more exercises. Its touch area is at least 48 × 48 px.
- **Dragging** starts at once on the handle, without a hold. The row is lifted (shadow), follows the finger up and down, and the others make room. Letting go puts it there. Near the upper or lower edge of the visible list, the page scrolls along.
- Leaving the list to the side or a `pointercancel` puts the row back. Nothing is saved until the plan is saved, as with every change in the editor.
- **Outside the handle** nothing changes: a tap opens the targets, a swipe to the side removes, a movement up or down scrolls.
- **Without dragging:** "Move up" and "Move down" stay in the sheet. With a keyboard, the arrow keys move the row while its handle has the focus. A screen reader hears "Leg press, 2 of 4" after a move.
- **Component:** `ReorderList` in `pumpen-ui`, generic, with `on_move(from, to)`. Where a row lands is a pure function with tests: `target_index(from, dy, heights) -> usize`, for rows of different height. The handle sets `touch-action: none`. With reduced motion the rows jump instead of sliding.

## Acceptance criteria

1. **Given** a plan with 5 exercises, **when** the last is dragged to the top and the plan is saved, **then** the order is changed in the editor, on the plan page and in a workout started from it. Check: browser
2. **Given** rows of different height (long names, 200 %), **then** the row lands where it was dropped. Check: test (`target_index`) and browser
3. **Given** a list longer than the screen, **when** a row is held at the lower edge, **then** the page scrolls and the row can be dropped further down. Check: browser
4. **Given** a touch on the row next to the handle, **then** tap, swipe to remove and scrolling work as before. Check: browser with touch events
5. **Given** a drag that is interrupted, **then** the old order is back. Check: browser
6. **Given** one exercise, **then** there is no handle. Check: browser
7. **Given** a changed order, **when** Back is used without saving, **then** "Save plan?" is asked. Check: browser
8. **Given** an iPhone and an Android phone, **then** dragging does not scroll the page or trigger the system's back gesture. Check: phone

## Out of scope

- The order inside a running workout; there a tap in "Exercises" already jumps to any exercise.
- The order of the plans themselves.

## Deviations

- The page scrolls along only once the finger has moved toward that edge, so picking up a row that is already there scrolls nothing. It stops when the end of the list is visible.
- "Leaving the list" means more than 48 px to its left or right; the row is then shown at its old place and stays there when let go. Above or below the list it goes to the first or last place. Changed after the first version, in which a row dragged past the end while the page scrolled along jumped back.
- A row is passed when the leading edge of the dragged row is beyond its middle, not its own middle, so that a tall row can reach both ends.
- The handle has no 48 px guard to the screen edge: it is at the right end of the row, as designed.
