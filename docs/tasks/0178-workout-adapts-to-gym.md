# 0178 – Workout adapts to the gym

| Field | Value |
| --- | --- |
| Issue | #178 |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#the-workout-at-a-gym), [0172](0172-core-adapt-plan-to-gym.md), [0174](0174-exercises-library-and-hub.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) |

## Goal

A workout started in a gym uses the machines of that gym, says clearly when an exercise is not possible there, and replaces it with one tap by a proposal that trains the same thing. The plan stays as it is unless the owner chooses otherwise.

## Context

Start workout (`screens/start.rs`) picks gym and plan and calls `Workout::start`. The workout (`screens/workout.rs`) logs sets with the magic button (ADR 0009) and already uses buttons and `Dialog`s inside the step ("Add a machine", "Which exercise?"). [0172](0172-core-adapt-plan-to-gym.md) provides `adapt::fit_plan`, `adapt::resolve` and `Step.replaces`.

## Acceptance criteria

1. **Given** a gym and a plan with two `Missing` steps, **when** both are chosen on Start workout, **then** a caption says "2 of 8 exercises are not here. The workout proposes replacements." and Start is not blocked. Check: phone
2. **Given** a workout started, **when** its steps are created, **then** each gets the machine resolved for this gym, never one of another gym. Check: test
3. **Given** a `Missing` step with proposals, **when** it is current, **then** a `Banner` says "Bench press is not at Gym B.", a caption names the first proposal and its reason, and the buttons "Use Chest press" and "Other options" are shown; no set can start until it is resolved or skipped. Check: phone
4. **Given** "Use Chest press", **when** tapped, **then** the step's exercise and machine change, `replaces` is the original, the toast "Chest press instead of Bench press" shows, the title keeps "Instead of Bench press", and the plan is unchanged. Check: test (step change) and phone
5. **Given** "Other options", **when** tapped, **then** a `Dialog` offers the other proposals, "Pick another exercise", "It is here: scan it", "Skip this exercise", and after a replacement "Back to Bench press" and "Replace in the plan too". Check: phone
6. **Given** "Replace in the plan too", **when** tapped, **then** that plan step's exercise changes and the toast "Plan changed" shows; nothing else changes the plan. Check: test and phone
7. **Given** "It is here: scan it" or "Add a machine" on a step, **when** the picked machine does not list the exercise, **then** the exercise is linked to it, the toast "Bench press is now on Flat bench" shows, and the step becomes ready. Check: phone
8. **Given** a `Missing` step without proposals, **when** current, **then** the banner says "No replacement found." with "Pick another exercise" first, and a hint opens the exercise hub when the original trains nothing known. Check: phone
9. **Given** `Unknown` steps, **when** the workout runs, **then** nothing differs from today. Check: phone
10. **Given** the magic button, **when** used, **then** its held moves behave as before. Check: phone

## Out of scope

- Remembering replacements per gym.
- Reordering steps during the workout.

## Deviations

- Criterion 2 was already done by 0172 (`Start` calls `adapt::resolve` and `Workout::start` takes the resolved machines); this PR adds no code for it.
- A replaced step that has no logged sets shows a plain "Other options" button under "Instead of ...", so "Back to ..." and "Replace in the plan too" can be reached after a replacement.
- "Replace in the plan too" keeps `replaces` on the workout step, so "Instead of ..." stays; the row disappears once the plan has the exercise. It also stores the replacement's machine as the plan step's preferred machine.
- "Skip this exercise" and "It is here: scan it" are only offered on a step that has no machine yet.
- The hint "Tell pumpen what ... trains" is shown with the "No replacement found." state only, as the design says.
- The start caption reads "The exercise is not here." when the plan has one step and it is missing.
- "Pick another exercise" lists every live exercise with a machine in the gym, also those that are not proposals.
