# 0194 – Core: workout summary, totals and personal bests

| Field | Value |
| --- | --- |
| Issue | to be created |
| Related | [0193 design](0193-workout-flow-and-results-design.md#data-and-pure-functions-in-pumpen-core), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md) |

## Goal

`pumpen-core` can say, for a finished workout and each person in it, how long they trained, how many exercises and sets they did, the measure-appropriate total, which sets were personal bests, and how it compares to the last time the same plan was done. The summary and history screens only display these results.

## Context

A `Workout` (`workout.rs`) has `plan`, `steps` and `participants` with `joined_at`/`left_at`; a `Set` (`logging.rs`) has `person`, `step`, `exercise`, `reps`, `weight` (`Grams`) or `level` (`Level`), `started_at`, `stopped_at` and soft delete; a `Skip` marks a step a person skipped. An `Exercise` has a `measure` (`kinds.rs`: Weight, Level, Duration). Nothing computes totals or bests today. All arithmetic stays in integers (ADR 0005). Only read: `workout.rs`, `logging.rs`, `kinds.rs`, `units.rs`, `exercise.rs`, `record.rs`, `testing.rs`.

## Design

New module `pumpen-core/src/stats.rs`, registered in `lib.rs`. Pure functions, no I/O:

- `e1rm(weight: Grams, reps: u32) -> Option<Grams>`: Epley, `w × (30 + r) / 30` rounded half up to the gram; `Some(w)` for 1 rep; `None` for 0 or more than 10 reps.
- `set_volume(set: &Set) -> u64`: reps × grams of a stopped set with a weight, else 0.
- `enum Total { Volume(u64), Level { max: Level, time_ms: i64 }, Time { longest_ms: i64, total_ms: i64 } }` and `exercise_total(measure, sets: &[&Set]) -> Total`. Set time is `stopped_at − started_at`, never negative.
- `struct ExerciseLine { exercise: RecordId, measure: Measure, sets: Vec<RecordId>, best_set: Option<RecordId>, total: Total }`, sets in `stopped_at` order; `best_set` is the session's best by the tie-break table of the design.
- `struct PersonSummary { person, duration_ms, exercises_seen, exercises_done, skipped, sets, volume: Option<u64>, lines: Vec<ExerciseLine> }`. `duration_ms` runs from the person's first `joined_at` to their last `left_at`, or to `ended_at`, or to the newest set time while running. `volume` is `Some` only if the person did a Weight exercise. Lines follow the order of the workout's steps.
- `summarize(workout, sets, skips, exercises) -> Vec<PersonSummary>`: one per participant in join order; only live, stopped sets of this workout count.
- `enum BestKind { HeaviestWeight, BestE1rm, HighestLevel, LongestSet }`, `struct Best { kind, set: RecordId }`, and `bests(person, exercise, measure, this_workout: &[Set], earlier: &[Set]) -> Vec<Best>`: a set of this workout beats every live stopped set of the same person and exercise in `earlier`; empty when `earlier` has none (first time). At most one best per kind.
- `previous_workout(workout, person, workouts, sets) -> Option<&Workout>`: the most recent live ended workout with the same `plan` (`Some`), started before this one, in which the person has a live stopped set.
- `enum Change { Up(i64), Down(i64), Same }`, `struct Comparison { volume_percent: Option<i64>, lines: Vec<(RecordId, Change)> }` and `compare(this: &PersonSummary, previous: &PersonSummary, sets) -> Comparison`: per exercise in both, the change of the best set's load (grams or level; for Duration the longest set in ms); volume percent rounded to whole percent, `None` if the previous volume is 0.
- `struct HistoryRow { workout: RecordId, started_at, duration_ms, plan: Option<RecordId>, people: Vec<RecordId>, sets: usize }` and `history_rows(workouts, sets, person: Option<&RecordId>) -> Vec<HistoryRow>`: live ended workouts, newest first; with a person, only workouts in which that person has a live stopped set.

## Acceptance criteria

1. **Given** 100 kg × 5, **when** `e1rm` runs, **then** it returns 116 667 g; 80 kg × 1 gives 80 kg; 11 reps or 0 reps give `None`. Check: test
2. **Given** a person with three Weight sets (60 kg × 10, 60 kg × 10, 60 kg × 8), **when** summarized, **then** the line's total is `Volume(1 680 000)` and `volume` is `Some(1 680 000)`. Check: test
3. **Given** Level and Duration exercises, **when** summarized, **then** the totals are the highest level with the summed time, and the longest and summed time; a person with only these has `volume: None`. Check: test
4. **Given** a deleted set, a running set and a set of another workout, **when** summarized, **then** none of them counts. Check: test
5. **Given** a person who joined late and left early, **when** summarized, **then** `duration_ms` is from join to leave, and a skipped step counts in `skipped`, not in `exercises_done`. Check: test
6. **Given** no earlier sets of the exercise, **when** `bests` runs, **then** it is empty. Check: test
7. **Given** earlier best 80 kg × 6, **when** this workout has 80 kg × 8, **then** `HeaviestWeight` is not reported (same weight) but `BestE1rm` is; 82.5 kg × 3 gives `HeaviestWeight`. Check: test
8. **Given** two ended workouts of the same plan and one of another plan, **when** `previous_workout` runs for the newest, **then** it returns the older same-plan workout in which the person logged; a workout without a plan returns `None`. Check: test
9. **Given** two summaries, **when** compared, **then** a heavier best gives `Up(2500)`, an equal one `Same`, and volume 4 000 kg after 4 250 kg gives `-6`. Check: test
10. **Given** workouts of two people, **when** `history_rows` runs with a person, **then** only that person's workouts are listed, newest first, running and deleted workouts left out. Check: test

## Out of scope

- Progress series and thinning ([0195](0195-core-exercise-progress-series.md)).
- Any screen.
- Pounds.

## Deviations

none
