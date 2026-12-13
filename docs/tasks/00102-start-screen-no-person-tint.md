# 00102 – Start workout: no full-screen person color

| Field | Value |
| --- | --- |
| Issue | #102 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [#42](0042-screen-start-workout.md) |

## Goal

The Start workout screen keeps the app's base color. A person with a strong color (for example red) no longer turns the whole screen into that color.

## Context

- The owner reported the screen as "completely red" on the phone. It is not a bug of the code: the screen was tinted in the color of the selected person by design ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), "The avatar carousel").
- The tint is useful while a set is logged, so the workout screen keeps it. On the start screen the avatars already show who is selected, and a full-screen color hurts readability.
- Files: `pumpen-web/src/screens/start.rs` only.

## Acceptance criteria

1. **Given** a selected person with a red color, **when** Start workout is shown, **then** the background is the base color and the avatar still shows the person's color. Check: phone
2. **Given** the workout screen, **when** it is shown, **then** it is tinted in the active person's color as before. Check: phone

## Out of scope

- Changing the tint of the workout screen and the ADR text.

## Deviations

none
