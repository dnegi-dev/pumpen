# 0044 – Plan wizard: build a plan from machines you scan or type

| Field | Value |
| --- | --- |
| Issue | #44 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [overview §3](../architecture/overview.md#3-scope), [overview §4](../architecture/overview.md#4-quality-goals) |

## Goal

A plan is created step by step by identifying machines (scan or number) instead of typing exercises, with target sets and reps per step.

## Context

- **Release:** v0.1, wave 5 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#35](./0035-core-plans-and-workout-structure.md), [#34](./0034-core-machines-and-identification.md), [#31](./0031-ui-input-components-and-wizard.md), [#40](./0040-screen-identify-machine.md), [#37](./0037-web-app-shell-and-navigation.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/screens/plan.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Quality goal 4: plans are built from machine metadata instead of typing. Each step is added by the identify screen with the plan-wizard intent, which returns the machine and its exercise. If a machine has several exercises, the user picks one.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): wizards use one step per screen with Next (right) and Back (left) on the magic button, both held.
- Replace the stub `pumpen-web/src/screens/plan.rs`; do not edit other screens. The plan list is shown on the same screen's first step with a way to open or delete (soft delete) a plan.

## Steps

- Name → add exercises (repeat: identify a machine, pick the exercise, target sets and reps with `ValueField`s defaulting to 3 and 10) → order and remove → review and save (`Plan` validated by the core).

## Acceptance criteria

1. **Given** a plan with three machines scanned in the gym, **when** saved, **then** the plan shows three steps with the machines' exercises and targets. Check: phone
2. **Given** a step removed or moved in the review step, **when** saved, **then** the saved order matches the screen. Check: phone
3. **Given** a plan without a name or without steps, **when** Next is held on the last step, **then** refused with a message. Check: phone
4. **Given** a machine with two linked exercises, **when** scanned, **then** the user picks the exercise. Check: phone
5. **Given** the plan is used to start a workout, **when** the workout starts, **then** its steps match the plan. Check: phone
6. **Given** `plan.rs`, **when** it is searched for HTML tags in `view!`, **then** none found. Check: review

## Out of scope

- Typing a free-form exercise without a machine (use the machine flow).
- Sharing plans (v0.2).
- Supersets.

## Deviations

- The draft (name, steps, the pending machine) lives in a `thread_local` in `plan.rs`, because the screen is rebuilt when the identify screen goes back. It is kept only while the identify screen is open and dropped otherwise.
- A plan without a name or without steps is refused when Next is held on the step that needs it (name on step 1, steps on step 2), not only on the last step; the last step checks again with the core `validate`.
- Opening a saved plan loads it into the wizard (at the add-exercises step) and saving puts the same record, so it is an edit, not a copy. Delete asks first in a dialog, then soft-deletes.
- A machine without a live exercise is refused with a message instead of offering an empty choice.
- Order and remove use plain Up, Down and Remove buttons, not a swipe, since `pumpen-ui` has no reorder component. No component was missing for the screen itself.
- The magic button overlapping the end of a scrolled page is not worked around (a later UI task).
