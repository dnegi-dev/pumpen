# 0020 – Gesture engine in pumpen-ui: direction, edge guard and hold to confirm as plain Rust

| Field | Value |
| --- | --- |
| Issue | #20 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

The rules of the magic button and the carousel (direction, distance, hold ring, edge guard) exist as plain Rust that `cargo test` can prove, so the components on top stay thin.

## Context

- **Release:** v0.1, wave 1 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md). Start only when these are merged.
- **Files you own:** `pumpen-ui/src/gesture.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): a move needs the finger dragged to the end of its direction and held there until a ring fills (2 s by default); the move takes effect when the finger lifts after the ring is full. Lifting earlier, or leaving the end zone, cancels it. Touches that start within 48 CSS px of the left or right edge are ignored.
- [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md): gesture logic is plain Rust in `pumpen-ui`, tested without a browser. No `leptos` or `web-sys` type may appear in this file. Time is passed in as a number (`now_ms: f64`), never read from a clock.
- Turning the carousel and stepping a value need no hold ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md)); they use the swipe classifier below.

## Contract

- `Point { x: f64, y: f64 }`, `Direction { Up, Down, Left, Right }` with `opposite()` and `is_horizontal()`.
- `DragConfig { end_distance_px: f64, max_travel_px: f64, hold_ms: f64, edge_guard_px: f64 /* 48 */, dominance: f64 /* 1.5 */ }` with a `Default`.
- `classify(start, current, min_px, dominance) -> Option<Direction>`: the dominant axis wins only if its distance is at least `dominance` times the other axis, else `None`.
- `edge_blocked(x, viewport_width, guard_px) -> bool`.
- `DragState::begin(start, viewport_width, allowed: &[Direction], config) -> Option<DragState>` (`None` when the start is within the edge guard). `update(point, now_ms) -> DragFrame { offset: (f64, f64), direction: Option<Direction>, in_end_zone: bool, ring: f64 /* 0..=1 */ }`. The offset follows the finger along the chosen allowed direction only, clamped to `max_travel_px`; a direction that is not allowed gives zero offset. `release(now_ms) -> Outcome { Confirmed(Direction), Cancelled }`. `cancel()` for `pointercancel`.
- Hold rules: the ring starts when the finger enters the end zone (`distance >= end_distance_px`) and resets to 0 when it leaves it. `Confirmed` only if released inside the end zone with `ring == 1.0`.
- `SwipeConfig { min_px: f64, dominance: f64, edge_guard_px: f64 }` and `classify_swipe(start, end, viewport_width, allowed, config) -> Option<Direction>` for swipes without hold.

## Acceptance criteria

1. **Given** a drag that starts at x = 47 on a 400 px wide screen, **when** `begin` is called, **then** it returns `None`; at x = 48 it returns `Some`. Check: test
2. **Given** a drag to the right end zone held for `hold_ms`, **when** the finger lifts, **then** `release` returns `Confirmed(Right)`. Check: test
3. **Given** a drag held for less than `hold_ms`, **when** the finger lifts, **then** `Cancelled`. Check: test
4. **Given** the ring is full and the finger drags back to the middle, **when** it lifts, **then** `Cancelled`. Check: test
5. **Given** the finger leaves the end zone and re-enters, **when** `update` is called, **then** the ring restarts at 0. Check: test
6. **Given** a direction that is not in `allowed`, **when** the finger drags that way, **then** the offset stays zero and no ring starts. Check: test
7. **Given** a diagonal drag where neither axis dominates, **when** `classify` is called, **then** it returns `None`. Check: test
8. **Given** a swipe of enough distance but starting in the edge guard, **when** `classify_swipe` is called, **then** it returns `None`. Check: test
9. **Given** offsets beyond `max_travel_px`, **when** `update` is called, **then** the offset is clamped. Check: test

## Out of scope

- Leptos components and pointer events (the magic button and carousel tasks).
- Reading time or the viewport from the browser.

## Deviations

none
