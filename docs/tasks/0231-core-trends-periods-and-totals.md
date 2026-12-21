# 0231 – Core: local days, weeks, months and their totals

| Field | Value |
| --- | --- |
| Issue | #231 |
| Related | [0229 design](0229-tables-and-charts-design.md#pure-functions-in-pumpen-core), [0195](0195-core-workout-summary-and-bests.md), [0171](0171-core-muscle-groups-and-exercise-attributes.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md) |

## Goal

The core can group a person's workouts by local day, week and month and say per period how many workouts, how much time, how many sets, how much volume and cardio time there were, and which muscle groups were trained, so the summary and the Trends screen only format numbers.

## Context

`pumpen-core/src/stats.rs` has `summarize` (per person duration, sets, volume) and works in UTC (`Timestamp::to_utc_ymd`). Nothing groups workouts by local calendar periods. `Exercise.muscles` holds muscle keys, the first is the primary one; the built-in key `cardio` exists (`muscle.rs`).

- **Dependencies:** none.
- **Files:** `pumpen-core/src/trends.rs` (new), `pumpen-core/src/lib.rs` (one `pub mod trends;` line). No other file.

## Design

As the design's table "Pure functions in `pumpen-core`", without `best_events` (task 0232):

- `Day(i32)`: days since 1970-01-01 in local time; `from_ymd(y, m, d)`, `ymd()`, `weekday()` (Monday = 0). Reuse the civil-date algorithm of `record.rs` (copy it or make it `pub(crate)`; do not change `record.rs` behaviour).
- The caller passes `day_of: &dyn Fn(Timestamp) -> Day`. Provide `Day::utc(at)` and `Day::with_offset(at, minutes)` for tests and as building blocks.
- `PeriodKind::{Week, Month}`, `Period { kind, first: Day }` with `of`, `days`, `last`, `prev`, `next`, `contains`. A week starts on Monday.
- `WorkoutFacts`, `workout_facts(person, workouts, sets, exercises, day_of)`: live ended workouts with a live stopped set of the person; `day` is the local day of `started_at`; `duration_ms` as `stats::summarize` gives it for the person (call it with no skips); `sets`, `volume` (`Some` only with a weight set), `cardio_ms` (set time of exercises with `cardio` among their muscles). Sorted oldest first.
- `PeriodTotal`, `totals(facts, period)`; `trained_days(facts, period)`; `periods_back(period, n)`; `position_in_period(facts, workout, period)`.
- `Split { groups: Vec<(String, u32)>, not_set: u32, cardio_ms: i64 }`, `muscle_split(sets, exercises)`: one count per live stopped set for the primary muscle key; exercises without muscles go to `not_set`; primary `cardio` is left out of `groups` and its set time added to `cardio_ms` (cardio among secondary muscles also adds time, but the set still counts for its primary group); sorted by count, most first, then built-in order, then key.
- `not_trained(person, sets, exercises, period, day_of, lookback)`: keys (cardio excluded) with no set in `period` and at least one in the `lookback` periods before it.

## Acceptance criteria

1. **Given** a set at 23:30 UTC and a `day_of` with +60 minutes, **when** its day is computed, **then** it is the next calendar day; with UTC it is the same day. Check: test
2. **Given** a Sunday and a Monday, **when** `Period::of(Week, …)` is computed, **then** they are in different weeks and the week starts on Monday; months handle 28, 29, 30 and 31 days and the year change. Check: test
3. **Given** three workouts of Anna and one of Ben in one week, **when** `totals` is computed for Anna, **then** it counts 3 workouts, the sum of Anna's durations as `summarize` gives them, her sets and volume. Check: test
4. **Given** a soft-deleted workout or set, or a running workout, **when** facts are computed, **then** they are ignored. Check: test
5. **Given** only level and duration sets, **when** totals are computed, **then** `volume` is `None`. Check: test
6. **Given** a bike set of 12 minutes (muscles `cardio`), **when** `muscle_split` and `totals` are computed, **then** it is not in `groups` and adds 12 minutes to `cardio_ms`. Check: test
7. **Given** chest 8, triceps 6 and an exercise without muscles, **when** `muscle_split` is computed, **then** groups are chest then triceps, and `not_set` is 1. Check: test
8. **Given** calves trained two weeks ago but not this week, and forearms never, **when** `not_trained(…, lookback 4)` is computed for this week, **then** it is `["calves"]`. Check: test
9. **Given** `periods_back(week, 12)`, **when** computed, **then** it returns 12 consecutive weeks ending with `week`, oldest first. Check: test
10. **Given** four workouts in a week, **when** `position_in_period` is asked for the second, **then** it is `(2, 4)`. Check: test

## Out of scope

- `best_events` (task 0232).
- Any formatting text or UI.
- Changing `stats.rs`.

## Deviations

- `WorkoutFacts` also carries `started_at` (used to order workouts of one day and for `position_in_period`).
- `position_in_period` returns `Option<(u32, u32)>`: `None` when the workout is not in the period.
- `not_trained` counts every muscle of an exercise (primary and secondary) as trained.
- `workout_facts` and `muscle_split` take all sets and filter live and stopped themselves; `muscle_split` does not filter by person or period, the caller passes the sets it wants.
