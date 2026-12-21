# 0248 – Core: previous best, best weight per rep count, range with data

| Field | Value |
| --- | --- |
| Issue | #248 |
| Related | [0247 design](0247-past-workouts-and-results-design.md#pure-functions-in-pumpen-core), [0232](0232-core-best-events.md), [0195](0195-core-workout-summary-and-bests.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md) |

## Goal

The core can say by how much a new best beats the old one, which weight a person lifted best at each number of reps, and which chart range of an exercise has data, so the Summary and the exercise hub only format numbers.

## Context

`pumpen-core/src/stats.rs` has `bests` (which sets of a workout are bests, without the old value), `session_points`, `Range::{Months3, Year, All}` with `since`, `e1rm`, and the private helpers `is_live_stopped`, `set_time_ms`, `best_of`. [0232](0232-core-best-events.md) adds `best_events` to the same file.

- **Dependencies:** 0232 (same file).
- **Files:** `pumpen-core/src/stats.rs` only.

## Design

- `previous_best(person, exercise, kind: BestKind, earlier: &[Set]) -> Option<i64>`: the best value of `kind` among the person's live stopped sets of the exercise in `earlier`: `HeaviestWeight` the heaviest weight in grams; `BestE1rm` the best `e1rm` in grams (1 to 10 reps, as `e1rm`); `HighestLevel` the highest level; `LongestSet` the longest set time in ms. `None` without such a set. It uses the same keys as `bests`, so `value(new best) − previous_best` is always above 0.
- `best_value(kind, set) -> Option<i64>`: the same key for one set, public, so the screen gets the new value from the same rule.
- `RepBest { reps: u32, weight: Grams, at: Timestamp, workout: RecordId, set: RecordId }` and `rep_bests(person, exercise, sets, max_reps: u32) -> Vec<RepBest>`: for every rep count from 1 to `max_reps` that the person did on the exercise with a weight, the heaviest weight at exactly that count; on a tie the earliest set (`at` is its `started_at`). Then drop every row whose weight is less than or equal to the weight of a row with more reps. Sorted by reps, ascending. Live stopped sets only.
- `range_with_data(person, exercise, sets, now, min_sessions: usize) -> Range`: the first of `Months3`, `Year`, `All` in which `session_points` (any metric that has a value for every session, for example `LongestSet`) gives at least `min_sessions` points; `All` when none does.

## Acceptance criteria

1. **Given** earlier sets of 77.5 kg × 8 and 75 kg × 10, **when** `previous_best(HeaviestWeight)` is computed, **then** it is 77 500; for `BestE1rm` it is the larger Epley value of the two. Check: test
2. **Given** no earlier set, **when** `previous_best` is computed, **then** it is `None`. Check: test
3. **Given** a new best found by `bests`, **when** `best_value` of its set minus `previous_best` is computed, **then** the result is above 0 for every kind (weight, 1RM, level, duration fixture). Check: test
4. **Given** sets 100 kg × 1, 90 kg × 5, 85 kg × 5, 80 kg × 8, 80 kg × 6 and 75 kg × 10, **when** `rep_bests(…, 12)` is computed, **then** the rows are 1 → 100 kg, 5 → 90 kg, 8 → 80 kg, 10 → 75 kg (6 → 80 kg is dropped because 80 kg × 8 is at least as heavy with more reps). Check: test
5. **Given** two sets of 90 kg × 5 on different days, **when** computed, **then** the row has the earlier date. Check: test
6. **Given** a set of 15 reps, a removed set, another person's set and a set without weight, **when** computed with `max_reps` 12, **then** none of them appears. Check: test
7. **Given** two sessions in the last 3 months, **when** `range_with_data(…, 2)` is computed, **then** it is `Months3`; **given** the last two sessions 5 months ago, **then** `Year`; **given** two sessions 2 years apart, **then** `All`. Check: test

## Out of scope

- Changing `bests`, `best_events` or the Summary's choice of one best.
- Any text or UI.

## Deviations

- `range_with_data` uses `Metric::LongestSet` for the session count, as the spec suggests; a running set does not count.
- No storage change, so no migration.
