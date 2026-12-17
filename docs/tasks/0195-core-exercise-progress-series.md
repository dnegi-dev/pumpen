# 0195 – Core: progress series of one exercise

| Field | Value |
| --- | --- |
| Issue | to be created |
| Related | [0193 design](0193-workout-flow-and-results-design.md#progress-of-one-exercise), [0194](0194-core-workout-summary-and-bests.md) |

## Goal

`pumpen-core` turns all sets of one person and one exercise into a short series of points, one per workout, for the chosen metric and time range, so a chart on a 390 px screen stays readable and fast even after years of training.

## Context

[0194](0194-core-workout-summary-and-bests.md) adds `stats.rs` with `e1rm`, `set_volume` and the session best. This task adds to the same file. Only read: `stats.rs`, `logging.rs`, `kinds.rs`, `units.rs`, `record.rs`.

## Design

- `enum Metric { BestWeight, E1rm, Volume, HighestLevel, LevelReps, LongestSet, TotalTime }` and `metrics_for(measure) -> &'static [Metric]`: Weight → BestWeight, E1rm, Volume; Level → HighestLevel, LevelReps; Duration → LongestSet, TotalTime. The first is the default.
- `enum Range { Months3, Year, All }` and `Range::since(now: Timestamp) -> Option<Timestamp>` (90 and 365 days; `None` for All).
- `struct Point { at: Timestamp, workout: RecordId, value: i64, best: bool }`.
- `session_points(person, exercise, metric, sets, since: Option<Timestamp>) -> Vec<Point>`: live stopped sets of the person and exercise, grouped by workout; `at` is the first set's `started_at`; `value` is the session's metric (grams for weight metrics, level number, reps, ms); oldest first. Exactly one point has `best: true`, the highest value (the latest on a tie). A session where the metric has no value (E1rm with only sets above 10 reps) is left out.
- `thin(points, max: usize) -> Vec<Point>`: unchanged when `len ≤ max`; else one point per ISO week (the week's highest value, its date), and if still more than `max`, one per calendar month. The point with `best: true` survives with its own value. Order stays oldest first.
- `headline(points) -> Option<(Point, Option<Change>)>`: the best point, and the change from the first to the last point of the range (`Change` from 0194).

## Acceptance criteria

1. **Given** sets of one person in three workouts, **when** `session_points` runs with BestWeight, **then** there are three points with each session's heaviest weight, oldest first, and the heaviest marked `best`. Check: test
2. **Given** sets of another person, another exercise, a running set and a deleted set, **when** points are built, **then** none of them is used. Check: test
3. **Given** E1rm and a session with only 12-rep sets, **when** points are built, **then** that session has no point. Check: test
4. **Given** `since` 90 days ago, **when** points are built, **then** older sessions are left out. Check: test
5. **Given** 200 points over 3 years, **when** `thin(points, 60)` runs, **then** the result has at most 60 points, is in order, and keeps the best point. Check: test
6. **Given** 40 points, **when** `thin(points, 60)` runs, **then** they are returned unchanged. Check: test
7. **Given** each measure, **when** `metrics_for` runs, **then** it lists the metrics of the design with the default first. Check: test

## Out of scope

- Drawing the chart ([0197](0197-ui-line-chart-and-stat.md)) and the hub ([0202](0202-exercise-progress-on-hub.md)).
- Averages, moving averages, trend lines.

## Deviations

none
