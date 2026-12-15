# 0116 – Core: time-only exercises and choice settings

| Field | Value |
| --- | --- |
| Issue | #116 |
| Related | [ADR 0008](../adr/0008-typed-machine-settings-and-participants.md), [#24](0024-core-machine-settings.md), [#38](0038-core-set-logging.md) |

## Goal

The core can describe a machine without a weight (a stepper, a treadmill) and a setting that is picked from a list (a treadmill program), so that screens can build on it.

## Context

- `Measure` has only `Weight` and `Level`. `stop_set` needs at least 1 rep, which makes no sense for a treadmill.
- `SettingKind` has `Number`, `Letter` and `OnOff`. Speed and incline fit `Number`. A program such as "Fat burn" or "Hills" does not.
- The owner scanned a Technogym stepper (QR `05-00017617`) and a treadmill. No official QR format or model page is verified, so the catalog stays unchanged ("honest data only").
- Files: `kinds.rs`, `logging.rs`, `settings.rs`, `catalog.rs`, `machine.rs` in `pumpen-core`. Because the new variants break exhaustive `match` in `pumpen-web`, add the smallest compiling arm there (`screens/workout.rs`, `screens/machine.rs`) and nothing else. Tasks #117 and #118 build the real screens.

## Contract

- `Measure::Duration`: serde `"duration"`. A set has neither weight nor level. It needs no reps; its length is `stopped_at - started_at`.
- `update_values(.., Measure::Duration, .., Some(_))` returns `WrongMeasure`; `None` is fine.
- `stop_set(set, measure, clock)`: reps ≥ 1 is required only when `measure != Duration`. Update all callers.
- `SettingKind::Choice { options: Vec<String> }` and `SettingValue::Choice(u32)` (the index). `SettingKind::new_choice(options)` errors with `InvalidRange` for fewer than 2 options, an empty or duplicate name (ignoring case), or more than 30 options. `value_choice(index)`, `accepts` and `step` (clamped, no wrap) work like `Number`.
- `CatalogKind::Choice(&'static [&'static str])` converts to `SettingKind::Choice` in `machine.rs`.
- Stored data without the new variants still loads.

## Acceptance criteria

1. **Given** an exercise measured by `Duration`, **when** a set is stopped with no reps, **then** it is stopped. Check: test
2. **Given** a `Weight` exercise, **when** a set is stopped with no reps, **then** `RepsMissing` as before. Check: test
3. **Given** a `Duration` set, **when** a weight or level is passed, **then** `WrongMeasure`. Check: test
4. **Given** a choice kind with 3 options, **when** stepped past the last option, **then** it stays on the last. Check: test
5. **Given** options with a duplicate or a single option, **when** the kind is built, **then** `InvalidRange`. Check: test
6. **Given** a `Choice` value from storage with an index outside the options, **when** `accepts` is asked, **then** false. Check: test
7. **Given** `Measure::Duration` is serialized, **then** it is `"duration"`. Check: test

## Out of scope

- Screens (#117, #118), catalog entries, QR patterns, showing the duration in a history.

## Deviations

None from the contract. The minimal arms in `pumpen-web/src/screens/workout.rs` show a `Choice` as its option labels and a `Duration` exercise with no load field; the real screens follow in #117 and #118.
