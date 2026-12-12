# 0043 – Workout screen: magic button sets, values, settings with the keep question, carousel switching

| Field | Value |
| --- | --- |
| Issue | #43 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [overview §3](../architecture/overview.md#3-scope) |

## Goal

At the machine, the user logs each set with one hand: start and stop with the magic button, adjust reps, weight and machine settings above, see whose set it is, and move to the next exercise.

## Context

- **Release:** v0.1, wave 5 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#38](./0038-core-set-logging-and-active-person.md), [#24](./0024-core-machine-settings.md), [#23](./0023-core-weights.md), [#34](./0034-core-machines-and-identification.md), [#31](./0031-ui-input-components-and-wizard.md), [#32](./0032-ui-magic-button.md), [#33](./0033-ui-avatar-and-carousel.md), [#37](./0037-web-app-shell-and-navigation.md), [#42](./0042-screen-start-workout.md), [#40](./0040-screen-identify-machine.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/screens/workout.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): Up starts the set, Down stops it, Right is the next exercise for the active person (a skip if nothing was logged), Left is back. Every move is held. Pressing the button shows the legend.
- [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md): the settings view shows, for each field, the override for this exercise, else the machine default, else nothing. A value changed during an exercise applies at once. After the set, the screen asks (`Dialog`): keep for the machine, for the machine and this exercise, or neither; a per-exercise-only machine offers only the second. The question is `offered_choices`/`apply_keep` from the core.
- [ADR 0005](../adr/0005-weights-as-integer-grams.md): the weight `ValueField` steps through the machine's own weight list; a tap types any weight (`parse_kg`), shown with a marker as off-list.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): the screen is tinted in the active person's color; after a set is stopped the carousel turns to the next participant per the phone setting (`next_active`); each participant can have one running set, and turning the carousel does not stop it. Swipe down and up on the carousel join and leave people during the workout, held.
- The workout screen does not scroll as a page. Saving: a set is saved when it starts and on every value change; it shows as logged only after the write succeeded.
- Replace the stub `pumpen-web/src/screens/workout.rs`; do not edit other screens. If the workout has no steps or the current step has no machine, offer to add one through the identify screen (`IdentifyIntent`).

## Layout

- Top: carousel (small), the exercise name and step counter, the values for the set (reps and weight or level `ValueField`s), and the settings fields as `ValueField`, `Toggle` or letter fields. Bottom: the magic button. The legend is named by the screen ("Start set", "Stop set", "Next exercise", "Back").

## Acceptance criteria

1. **Given** a workout with two people, **when** A starts a set (Up held) and stops it (Down held), **then** the set is saved with reps, weight and the settings snapshot, and the carousel turns to B. Check: phone
2. **Given** A has a running set, **when** the carousel is turned to B and B starts a set, **then** A's set is still running (turning stops nothing) and both sets are saved. Check: phone
3. **Given** the seat is changed from 4 to 6 during a set, **when** the set stops, **then** a question offers the keep options; choosing machine and exercise stores an override and the next workout shows 6 for that exercise only. Check: phone
4. **Given** a per-exercise-only machine, **when** the question appears, **then** only the exercise option is offered. Check: phone
5. **Given** the next move (Right held) on a step where the person logged nothing, **when** released, **then** that person's step is skipped; the other person stays on the step. Check: phone
6. **Given** a weight is typed that is not in the machine's list, **when** the set is saved, **then** the exact weight is stored and shown with the marker. Check: phone
7. **Given** a third person is swiped in during the workout, **when** they log a set, **then** their join time is later and earlier steps are not forced on them. Check: phone
8. **Given** the app is closed during a running set and reopened, **when** the app starts, **then** it opens the workout with the running set intact. Check: phone
9. **Given** `workout.rs`, **when** it is searched for HTML tags in `view!`, **then** none found. Check: review

## Out of scope

- Rest timers, PRs and charts (v0.2).
- Ending-the-workout summary beyond a plain "Done" that sets `ended_at`.
- Editing earlier sets.

## Deviations

none
