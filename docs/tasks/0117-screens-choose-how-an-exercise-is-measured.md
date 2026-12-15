# 0117 – Screens: choose how an exercise is measured

| Field | Value |
| --- | --- |
| Issue | #117 |
| Related | [#116](0116-core-time-only-exercises-and-choice-settings.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

When the owner sets up a machine, they choose what each set is measured by: weight, level or time only. A stepper or a treadmill then logs without a weight.

## Context

- `identify.rs` and `machine.rs` create the exercise with `Measure::Weight` fixed; there is no way to pick another one.
- The workout screen already shows a level field for `Measure::Level`. `Measure::Duration` (#116) has neither load nor reps.
- Files: `screens/identify.rs`, `screens/machine.rs`, `screens/workout.rs`. Use existing generic components; add one to `pumpen-ui` only if a choice control is missing (no domain words).

## Acceptance criteria

1. **Given** a new machine, **when** it is set up, **then** a choice "Weight / Level / Time only" is shown, with Weight preselected. Check: phone
2. **Given** a machine saved with Time only, **when** a set is logged, **then** the workout screen shows no reps and no weight or level field, and stopping needs no reps. Check: phone
3. **Given** a Time only set, **when** it stops, **then** the elapsed time is shown as minutes and seconds. Check: phone
4. **Given** a machine with an existing exercise, **when** its measure is changed, **then** a `Dialog` warns that old sets keep their values before it is saved. Check: phone
5. **Given** the choice, **when** the screen shows it, **then** it follows ADR 0012 (bar Back/Next, plain taps). Check: phone

## Out of scope

- Choice settings (#118), a duration history, catalog entries.

## Deviations

- The measure choice reuses the existing `Choice` chips of `pumpen-ui`; no new component.
- The choice is shown where a new exercise is made: when a new machine is created (Identify: the "new code" form and the catalog confirm step, only when an exercise is created) and when a new exercise is created on the Machine screen.
- Changing the measure of an existing exercise is done on the Machine screen, in the list of linked exercises, and asks in a `Dialog` first.
- The elapsed time of a stopped Time only set is shown as a message (`Time: 3 min 5 s`) after the stop.
