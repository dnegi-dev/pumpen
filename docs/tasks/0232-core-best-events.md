# 0232 – Core: every new best over time

| Field | Value |
| --- | --- |
| Issue | #232 |
| Related | [0229 design](0229-tables-and-charts-design.md#b-trends-weeks-and-months), [0195](0195-core-workout-summary-and-bests.md), [0193 personal bests](0193-workout-flow-and-results-design.md#personal-bests) |

## Goal

The core lists every personal best a person set, oldest first, so the Trends screen can show "New bests" of a week or month without recomputing `bests` for every workout.

## Context

`stats::bests(person, exercise, measure, this_workout, earlier)` finds the bests of one workout and one exercise. The summary shows at most one best per exercise (the heaviest weight wins over the est. 1RM). Calling `bests` for every workout and exercise is quadratic in the number of sets.

- **Dependencies:** none.
- **Files:** `pumpen-core/src/stats.rs` only.

## Design

- `BestEvent { workout: RecordId, at: Timestamp, exercise: RecordId, kind: BestKind, set: RecordId }`, `at` is the workout's `started_at`.
- `best_events(person, workouts, sets, exercises) -> Vec<BestEvent>`: for each live workout (oldest first by `started_at`) and each exercise the person did in it, at most one event, chosen with the summary's priority (`HeaviestWeight` before `BestE1rm`; `HighestLevel`; `LongestSet`). "Earlier" means what `bests` means: live stopped sets stopped before this workout's `started_at`. The first workout with an exercise has no event.
- One pass per exercise over its sets sorted by time, keeping the running maxima; no call of `bests` inside a loop over workouts.

## Acceptance criteria

1. **Given** a fixture of 10 workouts with weight, level and duration exercises, **when** `best_events` is computed, **then** for every workout and exercise it agrees with `bests` followed by the summary's choice of one. Check: test
2. **Given** an exercise done once, **when** computed, **then** it has no event. Check: test
3. **Given** a heavier weight and a better 1RM in the same workout, **when** computed, **then** one event of kind `HeaviestWeight`. Check: test
4. **Given** a removed workout or set, **when** computed, **then** it neither creates nor blocks an event. Check: test
5. **Given** another person's sets, **when** computed for Anna, **then** they are ignored. Check: test

## Out of scope

- Grouping events by period (the screen filters by `at` with `trends::Period`).
- UI.

## Deviations

- Sets of removed workouts are ignored as well (they neither create nor block an event); a running workout counts as a live workout.
