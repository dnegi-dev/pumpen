# 0191 – Workout without a colored background

| Field | Value |
| --- | --- |
| Issue | #191 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) |

## Goal

The workout screen has the normal app background, like every other screen, instead of the active person's color.

## Context

[ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) tints the whole workout screen in the active person's color. In `screens/workout.rs` the `Tint` component wraps the screen and `tint()` returns the person's color (`NEUTRAL_TINT` without a person). The owner does not want the colored background. Who is active stays visible in the avatar carousel (photo or initials in the person's color, the active one in the middle, the others dimmed).

## Acceptance criteria

1. **Given** the workout screen, **when** it opens or the carousel is turned, **then** the background is the normal page background in light and dark mode, never a person's color. Check: phone
2. **Given** the carousel, **when** the active person changes, **then** the avatar in the middle still shows that person's color, photo or initials. Check: phone
3. **Given** ADR 0009, **when** this task is done, **then** a short amendment states that the tint was dropped and the carousel alone shows the active person; the "Negative" consequence about stray swipes is updated. Check: docs
4. **Given** the `Tint` component in `pumpen-ui`, **when** nothing uses it any more, **then** it is removed together with its CSS and tests, or kept only if another screen uses it. Check: clippy and grep

## Out of scope

- Any other color or contrast change in the workout.
- The carousel's own look.

## Deviations

None yet.
