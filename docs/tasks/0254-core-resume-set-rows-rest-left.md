# 0254 – Core: resume mid-exercise, set rows, rest countdown and workout settings

| Field | Value |
| --- | --- |
| Issue | #254 |
| Related | [0253 design](0253-workout-experience-design.md#data-and-pure-functions), [0197](0197-core-last-time-rest-and-finish.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md) |

## Goal

The core can tell the workout screen where a person was after a reload, which rows the set table has, how long a rest still lasts, and how the next set is prefilled after a deliberate change; and it stores three new phone settings.

## Context

`pumpen-core/src/logging.rs` has `current_step` (first step without any set or skip), `last_time`, `prefill`, `rest_ms`, `rest_ready`, `RestReminder` and `AppSettings`. The screen keeps the step a person stays on after a set in memory only, so a reload moves a person with 1 of 3 sets to the next exercise. `prefill` takes last time's next set even when the owner changed the load on purpose.

- **Dependencies:** none. `logging.rs` is also touched by #244 (`UiScale`); do not run both at the same time.
- **Files:** `pumpen-core/src/logging.rs`, `pumpen-web/src/screens/start.rs` (its `AppSettings { … }` literal gets the three new fields). No other file.

## Design

- `resume_step(workout, person, sets, skips) -> Option<RecordId>`: with no running set of the person, take the person's newest live set in the workout (by `started_at`); return its step if that step has fewer stopped live sets of the person than its `target_sets` and no live skip of the person. Else `None` (the caller falls back to `current_step`).
- `set_rows(target_sets: u32, running: Option<&Set>, done_now: &[&Set], last_time: &[&Set]) -> Vec<SetRow>` with `SetRow { number: u32, last: Option<&Set>, today: RowToday, extra: bool }` and `RowToday::{Done(&Set), Running(&Set), Next, Later}`. Row count = max(`target_sets`, done + running, `last_time.len()`), at least 1. `done_now` sorted by `stopped_at`; the running set follows them; the first row after them is `Next` (none while a set runs), then `Later`. `extra` = number > `target_sets`.
- `RestLeft::{Left(i64), Over(i64)}` and `rest_left(rest_ms: i64, reminder: RestReminder, adjust_ms: i64) -> Option<RestLeft>`: `None` for `Off`; target = reminder + adjust, clamped to 15 000 … 600 000 ms (constants `REST_MIN_MS`, `REST_MAX_MS`, assumptions A6 of the design); `Left(target − rest)` while above 0, else `Over(rest − target)`.
- `prefill` change for the second and later sets (`done > 0`): let `prev` = the last set done now and `n` = done. If last time has a set number `n` (index `n − 1`) with the same load as `prev`, behave as today (last time's set `n + 1`, else `prev`). Otherwise take `prev`'s load, and the reps of last time's set `n + 1` if it exists, else `prev`'s reps. The running set and the first set rules stay.
- `AppSettings` gets `rest_sound: RestSound` (`Off` default, `Beep`), `screen: WorkoutScreen` (`KeepOn` default, `Normal`) and `suggestions: Suggestions` (`Show` default, `Hide`), each `#[serde(default)]`, snake_case like the other enums. `AppSettings::new` sets the defaults.

## Acceptance criteria

1. **Given** a person with 1 of 3 sets on step 1 and no set elsewhere, **when** `resume_step` runs, **then** it returns step 1. Check: test
2. **Given** 3 of 3 sets on step 1, or a skip of step 1 by the person, or a running set, **when** `resume_step` runs, **then** it returns `None`. Check: test
3. **Given** a newer set on step 2 than on step 1, **when** `resume_step` runs, **then** it looks only at step 2. Check: test
4. **Given** target 3, 2 done, no running, last time 4 sets, **when** `set_rows` runs, **then** 4 rows: Done, Done, Next, Later, and row 4 is extra with last time's set 4. Check: test
5. **Given** a running set as the third set, **when** `set_rows` runs, **then** row 3 is Running and no row is Next. Check: test
6. **Given** reminder 90 s, rest 60 s, adjust +15 s, **when** `rest_left` runs, **then** `Left(45 000)`; **given** rest 120 s and adjust 0, **then** `Over(30 000)`; **given** adjust −120 s, **then** the target is 15 s; **given** `Off`, **then** `None`. Check: test
7. **Given** last time 60 kg × 10, 10, 10 and set 1 done now at 62.5 kg × 10, **when** set 2 is prefilled, **then** 62.5 kg × 10. Check: test
8. **Given** last time 60, 62.5, 65 kg and set 1 done now at 60 kg, **when** set 2 is prefilled, **then** 62.5 kg (the pattern is followed). Check: test
9. **Given** stored settings without the new fields, **when** they are read, **then** `Off`, `KeepOn` and `Show`. Check: test
10. **Given** the workspace, **when** fmt, clippy and tests run, **then** they pass. Check: test

## Out of scope

- Any screen change other than the `start.rs` literal.
- Saving the ±15 s adjustment.

## Deviations

- `prefill` for a changed load: when last time has no set `n + 1`, the reps of the set just done are kept (as the spec says); when the load changed and last time has set `n + 1`, its reps are used with the set just done's load.
- The existing test `prefill_follows_last_time_by_set_number` was updated: with 62 kg done against last time's 60 kg set 2, the next set now keeps 62 kg (it used to jump to 55 kg).
- No migration: the three new `AppSettings` fields are `#[serde(default)]`, so old stored data reads with `Off`, `KeepOn`, `Show` (tested).
