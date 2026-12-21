# 0287 – Swipe a row to delete it

| Field | Value |
| --- | --- |
| Issue | #287 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) (edge rule), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0035](0035-core-plans-and-workout-structure.md), [0258](0258-workout-set-table-and-extra-sets.md) |

## Goal

The owner can delete an entry from a list by swiping its row sideways: a step of a plan, a plan in the plans list, and an exercise of a running workout. A dialog asks before anything is deleted. The buttons that delete today stay.

## Context

- A plan step is removed with a "Remove" button in its row (`screens/plan.rs`, `remove_step` in `pumpen-core/src/plan.rs`). A plan is deleted from a red row on its screen, behind a `Dialog` ("Delete plan?", `soft_delete`). A workout has no way to remove a step: `Workout` has `add_step` but no remove.
- AGENTS.md: a `Dialog` asks before an action deletes or overwrites data, in every navigation style.
- ADR 0009: horizontal swipes that start near the left or right edge of the screen collide with the system back gesture, so touches within 48 CSS px of an edge are ignored. `gesture.rs` has `edge_blocked`, `classify` and `classify_swipe` (`SwipeConfig`: 40 px minimum, dominance 1.5, edge guard 48 px). The ADR 0012 amendment limits the 48 px rule to the workout, but the system back gesture is the same on every screen, so this task applies the guard everywhere.
- A swipe cannot be found by looking, and it cannot be done by everyone (switch control, screen reader, a mouse without drag). WCAG 2.5.1 asks for a single-pointer alternative, so the swipe is an addition and never the only way.
- `pumpen-ui` holds every UI element as a generic component, with no domain words (ADR 0010). CSS lives in the module's `CSS` constant. Motion respects `prefers-reduced-motion` (`motion.rs`).

## Acceptance criteria

1. **Given** a list row wrapped in the new component, **when** the owner drags it left by at least 40 px and mostly horizontally, **then** the row follows the finger and a red area with the action's label ("Delete" or "Remove", set by the caller) shows behind it. Check: phone
2. **Given** a drag that passes about half of the row width (or a quick flick), **when** the finger lifts, **then** the row calls the caller's action and snaps back. The action opens the existing `Dialog`; nothing is deleted before the owner confirms. Check: phone
3. **Given** a shorter drag, **when** the finger lifts, **then** the row snaps back and nothing happens. Check: phone
4. **Given** a drag that starts within 48 CSS px of the left or right edge, **when** it moves, **then** the row does not move. Check: test (pure rule with `edge_blocked`), phone
5. **Given** a mostly vertical drag, **when** the owner scrolls the page, **then** the page scrolls and the row does not move. Check: phone
6. **Given** the owner cancels the dialog, **when** it closes, **then** the row is as before. Given the owner confirms, **then** the entry is deleted as the existing button does it (plan step: `remove_step` on the draft; plan: `soft_delete` and the toast "Plan deleted"). Check: phone
7. **Given** any row that has the swipe, **when** the owner does not swipe, **then** the existing way to delete is still there and works: the "Remove" button of a plan step and the red row of a plan. For a screen reader the row announces the action, and the action is also reachable as a button. Check: phone
8. **Given** a running workout, **when** the owner swipes a step in the list of exercises ("Go to exercise"), **then** a dialog asks "Remove {exercise} from this workout?" and, on confirm, the step is removed and the carousel moves to a neighbour step. Check: phone
9. **Given** a workout step that has logged sets, **when** it is swiped, **then** it is not removed: the row does not take the swipe, and the screen says "{exercise} has sets. Delete them first." Check: test for the core rule, phone
10. **Given** `Workout::remove_step`, **when** it runs on a running workout for a step without live sets, **then** the step is gone, the others keep their order, and an unknown step or an ended workout is an error. Check: test
11. **Given** the swipe on the plans list and on the plan step list, **when** the owner uses the held, the instant or the bar navigation style, **then** the swipe works the same; it does not use the magic button or the bar. Check: phone
12. **Given** the UI size is 200 % on 390 px, **when** a row is dragged, **then** nothing scrolls sideways and the red area is readable. Given reduced motion is on, **then** the row moves with the finger but the snap back is immediate. Check: phone
13. The component has unit tests for its pure rules (distance and flick threshold, edge guard, direction), as `gesture.rs` does. Check: test

## Out of scope

- Swiping to the right, or other actions than delete (archive, edit).
- Swipe in lists of exercises, machines, gyms, people and history. They keep their detail screens; the component can be added there later.
- An undo toast instead of the dialog.
- Deleting steps that have logged sets, and deleting sets (the fix-a-set dialog already does that).
- A change to the data format. The plan step removal and `soft_delete` exist; `Workout::remove_step` only changes the list of steps.

## Deviations

- The plans list had no delete of its own (the red "Delete plan" row sits in the plan wizard, and stays). A swipe on a plan row therefore opens the same "Delete plan?" dialog on the list and calls `soft_delete`, then shows the toast "Plan deleted".
- `Workout::remove_step(step, sets, clock)` takes the sets of the workout, because the "has sets" rule needs them. A new error `WorkoutError::StepHasSets` and a pure `step_has_sets` carry that rule. A step counts as having sets when any person has a live set on it, so every step in the "Done" group of the list is blocked.
- A swipe on a blocked row shows the note "{exercise} has sets. Delete them first." as a banner inside the "Go to exercise" dialog, because the page banner is hidden behind the dialog.
- The component takes `assist_label` for the hidden button. The plan step rows pass none, since they keep their visible "Remove" button; plans and workout steps pass one ("Delete plan {name}", "Remove {exercise}").
- The wrapper is a `div` with `role="presentation"` between the `ul` and the `li` of a plan step, so the row stays a list item for screen readers.
- Not fixed: at 200 % UI size the plan's order step already scrolls sideways before this task, because its Up, Down and Remove buttons do not fit next to the title. The swipe does not change that.
