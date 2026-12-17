# 0196 – Core: last time, prefill, rest, fixing sets and finishing

| Field | Value |
| --- | --- |
| Issue | to be created |
| Related | [0193 design](0193-workout-flow-and-results-design.md#prefill-rule), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) |

## Goal

The rules the running workout needs live in `pumpen-core` and are tested: what a person did last time, which values a set starts with, how long a set runs and how long a person rests, how a logged set is fixed or removed, and how a workout ends at a given time with running sets in it.

## Context

Today the prefill is a private function in the web crate (`Ctx::prefill` in `pumpen-web/src/screens/workout.rs`) and only sees the current workout's sets. `logging.rs` has `start_set`, `update_values`, `stop_set`, `current_step`, `next_active`; `workout.rs` has `Workout::end`, which uses the clock and refuses nothing about running sets. Only read and edit: `logging.rs`, `workout.rs`; read `units.rs`, `kinds.rs`, `weights.rs`, `testing.rs`.

## Design

In `logging.rs`:

- `last_time<'a>(person, exercise, workout: &RecordId, sets: &'a [Set]) -> Vec<&'a Set>`: the live stopped sets of the person and exercise in the most recent other workout (by its newest `stopped_at`), in `stopped_at` order.
- `prefill(input: PrefillInput) -> (u32, Option<Load>)` with `PrefillInput { running: Option<&Set>, done_now: &[&Set], last_time: &[&Set], target_reps: u32, measure: Measure, first_on_list: Option<Grams> }`, following the four steps of the design's Prefill rule. Reps are at least 1; Duration returns no load.
- `elapsed_ms(set, now) -> i64`: `now − started_at` while running, `stopped_at − started_at` after; never negative.
- `rest_ms(sets, workout, person, now) -> Option<i64>`: `now −` the person's newest `stopped_at` in the workout; `None` while the person has a running set or has no stopped set.
- `edit_stopped(set, measure, reps, load, clock) -> Result<(), LogError>`: only for a stopped set (else `LogError::NotStopped`, new variant); same rules as `update_values` plus reps at least 1 unless Duration.
- `remove_set(set, clock)`: soft delete with `RecordMeta::soft_delete`.
- `finish_running(sets, workout, measure_of: impl Fn(&RecordId) -> Measure, at, clock) -> (Vec<Set>, Vec<Set>)`: the running sets of the workout stopped at `at` with their values (to save), and those that cannot stop (no reps on a non-Duration exercise) soft-deleted (to save).

- `enum RestReminder { Off, S60, S90, S120, S180 }` (serde `snake_case`, default `S90`) with `millis() -> Option<i64>`, and a field `AppSettings.rest_reminder` with `#[serde(default)]`, so stored settings without it load as 90 s.
- `rest_ready(rest_ms, reminder) -> bool`: true once the rest reaches the reminder; always false for Off.

In `workout.rs`:

- `Workout::last_activity(&self, sets: &[Set]) -> Timestamp`: the newest of `started_at`, each participant's `joined_at`/`left_at`, and each live set's `started_at`/`stopped_at` of this workout. (`Set` lives in `logging.rs`; take `&[(Timestamp, Option<Timestamp>)]` or the slice of sets, whichever avoids a module cycle.)
- `Workout::end_at(&mut self, at: Timestamp, clock) -> Result<(), WorkoutError>`: like `end`, with `ended_at` and open `left_at` set to `max(at, started_at)`; `updated_at` is the clock's now. `end` calls `end_at(now)`.

## Acceptance criteria

1. **Given** a person who did leg press in two earlier workouts, **when** `last_time` runs, **then** it returns the sets of the newer one in order, and none of the current workout. Check: test
2. **Given** no running set, nothing done now and last time 60 kg × 10, 60 × 10, 55 × 8, **when** `prefill` runs, **then** it returns 10 reps and 60 kg; after two sets done now it returns 8 reps and 55 kg. Check: test
3. **Given** nothing done before, **when** `prefill` runs, **then** it returns the target reps and the first weight of the list (level 1 for Level). Check: test
4. **Given** a running set started 42 s ago, **when** `elapsed_ms` runs, **then** it returns 42 000; with a clock before `started_at` it returns 0. Check: test
5. **Given** a stopped set 84 s ago and no running set, **when** `rest_ms` runs, **then** it returns 84 000; with a running set it returns `None`. Check: test
6. **Given** a stopped set, **when** `edit_stopped` sets 0 reps on a Weight exercise, **then** it fails; with 8 reps and 62.5 kg it succeeds and touches `updated_at`; on a running set it fails with `NotStopped`. Check: test
7. **Given** two running sets, one with reps and one without on a Weight exercise, **when** `finish_running` runs, **then** the first is stopped at `at` and the second is soft-deleted. Check: test
8. **Given** a workout and sets, **when** `last_activity` runs, **then** it returns the newest of all their times. Check: test
9. **Given** `end_at` with a time before `started_at`, **when** it runs, **then** `ended_at` is `started_at`; on an ended workout it fails with `Ended`. Check: test
10. **Given** stored app settings without `rest_reminder`, **when** they load, **then** the reminder is 90 s; `rest_ready(89_000, S90)` is false and `rest_ready(90_000, S90)` true; Off is never ready. Check: test

## Out of scope

- Screens ([0198](0198-workout-last-time-and-timers.md), [0199](0199-workout-fix-a-set-and-finish.md)).
- Logging a set with Down alone (design proposal P2).

## Deviations

none
