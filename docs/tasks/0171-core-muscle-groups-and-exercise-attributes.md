# 0171 – Core: muscle groups and what an exercise trains

| Field | Value |
| --- | --- |
| Issue | #171 |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#data-model), [0162](0162-workout-types.md) |

## Goal

An exercise can say what it trains (one to three muscle groups, the first primary) and which workout types it belongs to, with types derived from the primary muscle by default. This is the data the gym adaptation ([0172](0172-core-adapt-plan-to-gym.md)) ranks replacements by.

## Context

`Exercise` (`pumpen-core/src/exercise.rs`) has name, kind, measure and aliases. Workout types (`workout_type.rs`) are six built-in keys plus own records in the store `workout_types`; this task copies that pattern for muscle groups. `FORMAT_VERSION` is 2 (`migration.rs`); new stores are listed in `record.rs` (`stores::ALL`) and are part of backups (`backup.rs`). The built-in list and default types are in the design's table.

## Acceptance criteria

1. **Given** the built-in muscle groups, **when** read, **then** there are the twelve of the design with stable keys, names and default types, and they are not stored. Check: test
2. **Given** an own muscle group name, **when** it is created, **then** it is stored in `muscle_groups`; an empty, longer than 30 characters or duplicate name (built-in or live own, ignoring case) is refused. Check: test
3. **Given** an exercise with `muscles = ["chest", "triceps"]` and no own types, **when** `effective_types` is asked, **then** it returns the defaults of Chest; with own types set it returns those; with no muscles and no types it returns none. Check: test
4. **Given** an exercise JSON from format 2 (no `muscles`, no `workout_types`), **when** it is read, **then** both are empty. Check: test
5. **Given** an exercise with more than three muscles or a duplicate key, **when** `set_muscles` is called, **then** it keeps the first three distinct keys in order. Check: test
6. **Given** an own muscle group used by exercises, **when** it is removed, **then** it is soft-deleted, the key leaves every exercise, and the changed exercises are returned for saving. Check: test
7. **Given** an own workout type used by exercises, **when** it is removed, **then** the key also leaves `Exercise.workout_types`. Check: test
8. **Given** `FORMAT_VERSION` 3, **when** a v1 or v2 backup is restored, **then** it loads, and a v3 backup with own muscle groups round-trips. Check: test

## Out of scope

- Any screen (tasks 0174, 0176).
- The starter suggestions ([0173](0173-core-starter-exercise-suggestions.md)).

## Deviations

- `workout_type::remove` now also takes the exercises and returns the changed plan and exercise indices as a pair (criterion 7); the Settings screen passes the exercises in and saves the changed ones.
- The two places that build an `Exercise` in `pumpen-web` and the Backup clean-up (which purges `muscle_groups` too) got one-line changes so the workspace compiles; no screen was added.
