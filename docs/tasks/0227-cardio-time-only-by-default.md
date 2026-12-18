# 0227 – Cardio exercises are time-only by default

| Field | Value |
| --- | --- |
| Issue | #227 |
| Related | [0117](0117-screens-choose-how-an-exercise-is-measured.md), [0116](0116-core-time-only-exercises-and-choice-settings.md), [0170 design](0170-exercise-gym-mapping-design.md) |

## Goal

An exercise that trains Cardio is measured by time without the owner choosing it: a set is its running time, with no weight, level or reps.

## Context

`Measure::Duration` exists ([0116](0116-core-time-only-exercises-and-choice-settings.md)): the length of a set is its time, and reps are not asked. The starter exercises Treadmill, Rowing machine, Cross trainer and Exercise bike already have it. For an own exercise, "Measured by" in the exercise form (`screens/exercise.rs`, add and edit) defaults to Weight, so a cardio exercise made by hand is logged with reps and weight unless the owner changes the field.

## Design

- **Default:** in the add form, choosing Cardio as a muscle sets "Measured by" to time only, as long as the owner has not changed that field in this form. Removing Cardio does not change it back. A starter suggestion keeps its own measure.
- **Edit:** an existing exercise is never changed by itself. Adding Cardio to it does not change its measure either.
- **Hint:** when "Measured by" was set this way, the row says "Time only (cardio)", so it is clear why. The owner can still choose Weight or Level.
- **Core:** a pure function `default_measure(muscles: &[String]) -> Measure` next to the muscle logic, tested natively: Cardio anywhere in the list gives `Duration`, otherwise `Weight`. The form calls it.
- No format change.

## Acceptance criteria

1. **Given** the add form, **when** Cardio is chosen as a muscle and "Measured by" was not touched, **then** it shows time only. Check: test (`default_measure`) and phone
2. **Given** the owner picked "Measured by" first, **when** Cardio is added after, **then** their pick stays. Check: phone
3. **Given** an existing exercise with Cardio and Weight, **when** it is opened, **then** nothing changes. Check: phone
4. **Given** a time-only cardio exercise in a workout, **when** a set runs, **then** the running time shows and the set logs without reps. Check: phone

## Out of scope

- Entering a duration by hand without Start and Stop.
- Totals of cardio time in the summary or the history (they already follow the measure, [0201](0201-workout-summary-screen.md)).

## Deviations

none
