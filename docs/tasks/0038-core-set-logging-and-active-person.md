# 0038 – Set logging: start and stop, running set per person, settings snapshot, next exercise, active person

| Field | Value |
| --- | --- |
| Issue | #38 |
| Related | [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md) |

## Goal

Sets can be started and stopped per person with a settings snapshot, the next exercise counts as a skip when nothing was logged, and the active person after a set follows the chosen mode.

## Context

- **Release:** v0.1, wave 4 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#24](./0024-core-machine-settings.md), [#35](./0035-core-plans-and-workout-structure.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/logging.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md) and [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) ("The avatar carousel", "Data"). A set is saved when it starts; while `stopped_at` is empty it is running. Each participant has at most one running set.
- Weight or level depends on the exercise's `Measure` ([ADR 0005](../adr/0005-weights-as-integer-grams.md)); a set never holds both.
- `AppSettings` is the one phone-wide record: who is active after a set and when the last JSON backup was made.

## Contract

- `Set` (`STORE = stores::SETS`): `workout`, `person`, `step`, `exercise` (the one actually done), `machine: Option<RecordId>`, `reps: Option<u32>`, `weight: Option<Grams>`, `level: Option<Level>`, `settings: SettingSnapshot`, `started_at`, `stopped_at: Option<Timestamp>`, `meta`. `is_swap(&Step) -> bool`.
- `start_set(workout, person, step, exercise, machine, measure, snapshot, sets, ids, clock) -> Result<Set, LogError>`: errors if the person is not an active participant, the step is not in the workout, or the person already has a running set.
- `update_values(set, reps, weight_or_level)`, validated against the exercise's `Measure` (a weight on a level exercise is an error). `stop_set(set, clock) -> Result<Set, LogError>`: reps must be at least 1, else `LogError::RepsMissing`.
- `current_step(workout, person, sets, skips) -> Option<&Step>`: the first step without a set or skip of that person. `next_exercise(workout, person, sets, skips, ids, clock) -> NextOutcome { Moved, Skipped(Skip), Finished }`: if the current step has no set of that person, a skip is created (a `Skip` as in the plans task), then the person moves on.
- `ActivePersonMode { NextInGroup, SamePerson, LongestRest }` and `next_active(mode, workout, current: &RecordId, sets) -> Option<RecordId>`: `NextInGroup` goes to the next active participant in join order, people who left are skipped, wrapping around; `SamePerson` stays; `LongestRest` picks the participant whose last stopped set is oldest (never-logged first, ties by join order).
- `AppSettings` (`STORE = stores::APP_SETTINGS`, one record): `active_person_mode: ActivePersonMode` (default `NextInGroup`), `last_json_export_at: Option<Timestamp>`, `last_gym: Option<RecordId>`, `meta`.

## Acceptance criteria

1. **Given** a person with a running set, **when** `start_set` runs for the same person, **then** `LogError`; another participant can start theirs at the same time. Check: test
2. **Given** a person who left or never joined, **when** `start_set` runs, **then** an error. Check: test
3. **Given** a level exercise and a weight value, and a weight exercise and a level value, **when** `update_values` runs, **then** both are errors. Check: test
4. **Given** a running set with 0 reps, **when** `stop_set` runs, **then** `RepsMissing`; with reps 8 it sets `stopped_at`. Check: test
5. **Given** a set started with a snapshot {seat: 4}, **when** the setting later changes, **then** the stored snapshot stays {seat: 4}. Check: test
6. **Given** a set on step 2 of a plan step with another exercise, **when** `is_swap` runs, **then** true; and for the planned exercise false. Check: test
7. **Given** person A with sets on steps 1 and 2 and person B with a set on step 1 only, **when** `current_step` is read, **then** A is on step 3, B on step 2. Check: test
8. **Given** B on step 2 with no set, **when** `next_exercise` runs for B, **then** a skip for step 2 is created and B moves to step 3; A is not affected; after the last step `Finished`. Check: test
9. **Given** three participants in join order, the second one left, **when** `next_active(NextInGroup)` runs from the first and from the third, **then** the third, then the first (wrapping, the one who left is skipped). Check: test
10. **Given** `LongestRest` with one person who never logged, **when** `next_active` runs, **then** that person. Check: test

## Out of scope

- Persisting records (screens use repositories).
- Rest timers or auto-stop.
- PRs and statistics (v0.2).

## Deviations

- `start_set` takes no `measure` argument: weight and level start empty and `update_values` validates them. It takes the `workout` and the existing `sets`, and also errors with `WorkoutEnded` and `UnknownStep`.
- `update_values(set, measure, reps, load, clock)` takes the exercise's `Measure` and a `Load` enum (`Weight(Grams)` or `Level(Level)`) as the weight-or-level value. It also takes the clock to touch the record.
- `stop_set` mutates the set in place and returns `Result<(), LogError>`; stopping twice is `AlreadyStopped`. The caller saves the set.
- `next_exercise` also takes `workout` and returns `Finished` when the skip cannot be made (person never in the workout, or the workout ended). `Moved` is returned only if the current step already has a set, which `current_step` never yields, so it is kept for the contract but not reachable in practice.
- `SamePerson` falls back to the next active participant when the current person has left.
- Added `running_set`, `Set::is_running` and `AppSettings::new`.
