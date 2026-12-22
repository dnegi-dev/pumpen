# 0300 – Core: propose the next workout, repeat one, weekly goal and month so far

| Field | Value |
| --- | --- |
| Issue | #300 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0231](0231-core-trends-periods-and-totals.md), [0195](0195-core-workout-summary-and-bests.md) |

## Goal

Pure functions that answer what the new Today, Finish and Progress screens ask: what is next, can I do that again, am I on track this week, and how is this month going. No screen changes.

## Context

All data exists: `Plan`, `Workout` (with `plan` and `steps`), `Set`, `trends::WorkoutFacts`. A new module `crates/pumpen-core/src/today.rs` owns the new functions (add it to `lib.rs`; this task is the only one that touches that file in its wave). Settings live in `AppSettings` (`logging.rs`); new fields use `#[serde(default)]`, so the data format stays at version 3.

## Design

- **`next_plan(person, plans, workouts, now) -> Option<RecordId>`**: among live plans with at least one step, the one whose last ended workout with this person is the oldest; a plan never used comes first; ties go by name. A plan is left out when it was neither used by the person nor changed (`updated_at`) in the last 42 days, unless that leaves none.
- **`repeat(last, gym, group, ids, clock) -> Workout`**: a new running workout with the steps of `last` in order, new step ids and the same targets, `plan` copied. A replaced step keeps the exercise that was really done and has no `replaces`. Machines are not copied: the caller passes the resolved ones, as `Workout::start` does.
- **`plan_from_workout(workout, sets, person, name, ids, clock) -> Plan`**: one plan step per step with a stopped set of the person, target sets = sets done, target reps = the most frequent reps (the higher one on a tie), at least 1.
- **`week_streak(facts, today, goal) -> u32`**: weeks in a row (Monday to Sunday) with at least `goal` trained days. The running week counts once its goal is reached; until then it does not end the streak. Goal 0 gives 0.
- **`month_so_far(facts, today) -> (u32, u32)`**: workouts of this month up to today, and of the month before up to the same day (its last day when that month is shorter).
- **`typical_minutes(plan, workouts) -> Option<u32>`**: the median duration of the last 5 ended workouts of the plan, rounded to 5 minutes; `None` with none.
- **`AppSettings.weekly_goal: u8`**: 0 (off) to 7, default 2; a value above 7 loads as 7.
- **`AppSettings.set_logging`**: enum `OneTap` (default) and `StartStop`.
- **`logging::log_set_now(...)`**: like `start_set` and `stop_set` in one call. `started_at` and `stopped_at` are both now. Same errors as `start_set`, and `RepsMissing` without reps. For `Measure::Duration` it takes a length and sets `started_at = now − length`.
- **`backup::needs_reminder`** gets the number of ended workouts in place of `has_data`: a first reminder is due only from the third workout on.

## Acceptance criteria

Each is a unit test in the module.

1. **Given** plans A and B and last workout A, **when** `next_plan` runs, **then** it is B; after B it is A; with three plans they take turns.
2. **Given** a plan last used 60 days ago and one used 5 days ago, **then** only the newer one is proposed; **given** only the old one, it is proposed.
3. **Given** a workout with a replaced step, **when** it is repeated, **then** the new one has new step ids, the exercise that was done and no end time.
4. **Given** 3 × 10, 10, 8 of an exercise and a skipped step, **when** `plan_from_workout` runs, **then** there is one step 3 × 10.
5. **Given** goal 2, two full weeks and one day in the running week, **then** the streak is 2; with a second day it is 3; an empty week in between resets it.
6. **Given** 31 March, **then** February is counted up to its last day.
7. **Given** settings saved before this task, **when** they load, **then** the goal is 2 and logging is `OneTap`.
8. **Given** `log_set_now` for a running, an inactive and a valid person, **then** the first two are errors and the third returns a stopped set.
9. **Given** 2 ended workouts and no backup, **then** no reminder; with 3 it is due.

## Out of scope

- Any screen, except the one-line change where `needs_reminder` is called in `screens/reminder.rs`.
- Changing the suggestion rule (0255).

## Deviations

- `repeat` takes the resolved machines as a `machines` slice, as `Workout::start` does.
- `log_set_now` takes reps, load and length in one `SetValues` struct, plus the `measure`.
- `plan_from_workout` keeps the machine of the last set of a step, and returns an unchecked plan
  (no steps when nothing was done); callers use `plan::validate`.
- `typical_minutes` is at least 5.
- `needs_reminder` counts ended workouts only, also after a first export: with sets in a running
  workout and no ended one, nothing is due.
- Besides the reminder call, `with_last_gym` in `screens/start.rs` names the two new settings.
