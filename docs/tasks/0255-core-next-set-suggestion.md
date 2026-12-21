# 0255 – Core: next-set suggestion with a rule the owner can read

| Field | Value |
| --- | --- |
| Issue | #255 |
| Related | [0253 design](0253-workout-experience-design.md#4-earlier-performance-and-suggestions), [ADR 0005](../adr/0005-weights-as-integer-grams.md) |

## Goal

For the first set of an exercise the core suggests a load and reps from the person's last two workouts with it, and returns the reason with its numbers, so the screen can say why. It also tells whether a set beat last time's set with the same number.

## Context

`logging::last_time` returns the stopped sets of the most recent other workout of a person and exercise. `weights::WeightList` has `next_after` and `prev_before`; `default_weights` gives a list for free weights. Levels go from 1 to 30. There is no suggestion logic.

- **Dependencies:** #231 (it also adds a line to `pumpen-core/src/lib.rs`; start after it is merged).
- **Files:** `pumpen-core/src/progression.rs` (new), `pumpen-core/src/lib.rs` (`pub mod progression;`). No other file.

## Design

Pure functions, no I/O, integer values. Each threshold is a named `pub const` with a doc comment saying it is an assumption of the 0253 design.

- `SuggestInput<'a> { measure: Measure, target_sets: u32, target_reps: u32, last: &'a [&'a Set], before_last: &'a [&'a Set], list: Option<&'a WeightList>, now: Timestamp }`. `last` is `last_time`; `before_last` is the same for the workout before it (a helper `session_before(person, exercise, workout, sets)` in this module finds it).
- `suggest(input) -> Option<Suggestion>` with `Suggestion { load: Load, reps: u32, reason: Reason }`. Rules in this order:
  1. `last` empty, or `measure == Duration` → `None`.
  2. Working load = the heaviest weight (or highest level) in `last`; working sets = sets at that load (`WARMUP_LIGHTER`: lighter sets are ignored).
  3. Newest `stopped_at` of `last` at least `LONG_BREAK_MS` (6 weeks) before `now` → same load, target reps, `Reason::LongBreak { weeks }`.
  4. Working sets ≥ `target_sets` and each has reps ≥ `target_reps` → next load (`next_after` on the list; level + 1 up to 30) with target reps, `Reason::AllHit { sets, reps, load }`; at the end of the list or level 30 → same load, `Reason::TopOfList { load }`.
  5. In both `last` and `before_last`, the best working set at the same working load has reps ≤ `target_reps − WELL_SHORT_REPS` (3) → previous load (`prev_before`; level − 1 down to 1) with target reps, `Reason::ShortTwice { reps: target_reps, load }`; at the bottom → same load, `Reason::BottomOfList { load }`.
  6. Else → same load, target reps, `Reason::SomeShort { done: Vec<u32>, load, reps: target_reps }`.
- `gain(set: &Set, last_same_number: Option<&Set>, measure: Measure) -> Option<Gain>` with `Gain::{MoreLoad(Grams), MoreLevel(u32), MoreReps(u32), Longer(i64)}`: more load wins over more reps; a lighter load is never a gain; Duration compares the times; `None` when equal, worse or without last time.

## Acceptance criteria

1. **Given** no last time, or a Duration exercise, **when** `suggest` runs, **then** `None`. Check: test
2. **Given** last time 60 kg × 10, 10, 10, target 3 × 10, a list with 62.5 kg, **when** `suggest` runs, **then** 62.5 kg × 10 with `AllHit { sets: 3, reps: 10, load: 60 kg }`. Check: test
3. **Given** last time 40 kg × 12 (warm-up), then 60 kg × 10, 10, 10, **when** `suggest` runs, **then** the warm-up is ignored and the result is as in 2. Check: test
4. **Given** last time 60 kg × 10, 9, 8, **when** `suggest` runs, **then** 60 kg × 10 with `SomeShort { done: [10, 9, 8] }`. Check: test
5. **Given** only 2 sets last time with target 3, all at 10 reps, **when** `suggest` runs, **then** the same load (`SomeShort`). Check: test
6. **Given** 65 kg best sets of 6 and 7 reps in the last two workouts, target 10, **when** `suggest` runs, **then** the previous list value with `ShortTwice`. Check: test
7. **Given** the top of the list, or level 30, **when** all sets hit, **then** the same load with `TopOfList`. Check: test
8. **Given** last time 7 weeks ago, **when** `suggest` runs, **then** the same load with `LongBreak { weeks: 7 }`. Check: test
9. **Given** a Level exercise with all sets hit at level 8, **when** `suggest` runs, **then** level 9. Check: test
10. **Given** a set 60 kg × 11 against last time's 60 kg × 10, **when** `gain` runs, **then** `MoreReps(1)`; **given** 62.5 kg × 8 against 60 kg × 10, **then** `MoreLoad(2 500 g)`; **given** 57.5 kg × 12, **then** `None`. Check: test
11. **Given** deleted sets, **when** any function runs, **then** they are ignored. Check: test

## Out of scope

- Any screen or setting; the screen uses this in #259.
- Rep ranges, RPE, per-exercise step sizes.

## Deviations

- `Load` is `Load::Weight(Grams) | Load::Level(Level)`; the spec used the name without defining it.
- A Weight exercise with no `list` never moves up or down (reported as `TopOfList` / `BottomOfList`).
- `WARMUP_LIGHTER` is a `bool` constant (true) so the rule has a named switch.
- `gain` on an equal load compares reps, so `MoreReps` also applies to Level; Duration `gain` needs both sets stopped.
