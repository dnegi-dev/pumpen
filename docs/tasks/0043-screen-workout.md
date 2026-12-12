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

- **Finish workout is held, not a Dialog.** The "Done" that sets `ended_at` is a button that opens an inline summary with a Cancel button; the held right move ("Finish workout") confirms and the left move ("Keep going") cancels. A `Dialog` covers the magic button (z-index 1000 over 500), so a held move could not be made under it. The screen re-registers its legend while the summary is shown.
- **The keep question and the exercise choice remain `Dialog`s**, as the spec asks. Their choices are plain taps, so the covered magic button does not matter there. Choosing the exercise of a newly added machine is an addition to the spec.
- **A stopped set keeps the person on the exercise.** The core's current step moves on as soon as a set exists, but a person does several sets per exercise. The screen keeps them on the exercise (and the legend "Next exercise" moves on) until they press Right; after an app restart a person with only stopped sets is shown the next unlogged exercise.
- **The settings snapshot follows changes made during the set.** `Set.settings` holds the values the set was done with, so a value changed while the set runs is written into it too. The question after the set still compares with the stored values; after a restart the unanswered changes of a running set are rebuilt from its snapshot.
- **Late joiners:** a person swiped in later starts at the latest exercise anyone had logged or skipped before they joined (the screen hides the earlier steps from the core calls), so earlier steps are not forced on them.
- **Adding a machine** uses the identify screen with intent `Pick` and `take_picked_machine()`: it becomes the machine of the current exercise without one, else a new step (3 sets of 10) is added; a machine with several exercises asks which.
- **Joining and leaving** is held on the carousel; leaving is refused while the person has a running set and for the last person in the workout.
- The carousel is the default size (the component has no small size); the legend labels are fixed, so "Start set" is shown also where a move is refused with a message.
- Nothing was run on a real phone; see the PR.
