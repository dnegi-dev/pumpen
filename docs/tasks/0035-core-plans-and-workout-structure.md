# 0035 – Plans and workouts: steps copied from a plan, participants joining and leaving, skips

| Field | Value |
| --- | --- |
| Issue | #35 |
| Related | [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [overview §3](../architecture/overview.md#3-scope) |

## Goal

A plan is a reusable ordered list of exercises, a workout copies its steps at the start, people can join late and leave early, and a skip belongs to one person and one step.

## Context

- **Release:** v0.1, wave 3 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md), [#25](./0025-core-people-gyms-exercises.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/plan.rs`, `pumpen-core/src/workout.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md) ("Workouts and participants"). A workout has a gym, an optional plan and ordered steps, one exercise per step. Editing the plan afterwards does not change running or finished workouts.
- The sets, swaps and the person's current step are the logging task. This task has no `Set`.
- All functions are pure: they take and return records, and the caller saves.

## Contract

- `Plan` (`STORE = stores::PLANS`): `name`, `steps: Vec<PlanStep { exercise: RecordId, machine: Option<RecordId>, target_sets: u32, target_reps: u32 }>`, `meta`. Rules: name trimmed and not empty, at least one step, targets at least 1. Pure helpers `add_step`, `remove_step`, `move_step`.
- `Workout` (`STORE = stores::WORKOUTS`): `gym`, `plan: Option<RecordId>`, `steps: Vec<Step { id: RecordId, exercise, machine: Option<RecordId>, target_sets, target_reps }>`, `participants: Vec<Participant { person, joined_at, left_at: Option<Timestamp> }>`, `started_at`, `ended_at: Option<Timestamp>`, `meta`.
- `Workout::start(gym, plan: Option<&Plan>, group: &[RecordId], ids, clock)` copies the plan's steps with new step ids. `add_step(exercise, machine, ...)` adds an ad-hoc step at the end. `join(person)` (error if already active; allowed again after leaving, as a new entry), `leave(person)`, `active_participants() -> Vec<&RecordId>` in join order, `end()`, `is_running()`.
- `Skip` (`STORE = stores::SKIPS`): `workout`, `person`, `step`, `meta`. `skip(workout, person, step, existing_skips, ids, clock) -> Result<Skip, _>` is idempotent for the same triple and errors for a step or person that is not in the workout.

## Acceptance criteria

1. **Given** a plan with 3 steps, **when** a workout starts from it and the plan is edited afterwards, **then** the workout keeps its 3 steps with new step ids. Check: test
2. **Given** a workout with no plan, **when** `add_step` runs twice, **then** two steps in order. Check: test
3. **Given** a group of 2 and a third person who joins later, **when** `active_participants` is read, **then** the order is join order with all 3; after `leave` of the first, only 2. Check: test
4. **Given** a person who is already active, **when** `join` runs, **then** an error; after a leave, `join` succeeds and creates a second entry. Check: test
5. **Given** a skip for person A on step 2, **when** the skips are read for A and B, **then** A has the skip, B does not; skipping the same step again returns the existing skip. Check: test
6. **Given** a skip for a person or step not in the workout, **when** `skip` runs, **then** an error. Check: test
7. **Given** a plan with an empty name, no steps or `target_sets` 0, **when** validated, **then** each is an error. Check: test
8. **Given** plan steps reordered with `move_step`, **when** read, **then** the order changed and the others kept their order. Check: test

## Out of scope

- Sets and swaps (logging task).
- Choosing a plan or a group in the UI (start screen).
- Editing a running workout's group beyond join and leave.

## Deviations

none
