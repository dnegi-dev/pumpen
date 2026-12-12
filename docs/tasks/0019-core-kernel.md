# 0019 – Core kernel: record identity, ports, in-memory store, units and format migration

| Field | Value |
| --- | --- |
| Issue | #19 |
| Related | [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md) |

## Goal

Every other core task builds on one shared set of types: record identity and change time, the clock and id ports, a repository port with an in-memory implementation, the weight and level newtypes, and the format-version migration chain.

## Context

- **Release:** v0.1, wave 1 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md). Start only when these are merged.
- **Files you own:** `record.rs`, `ports.rs`, `memory.rs`, `testing.rs`, `units.rs`, `kinds.rs`, `migration.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- This is the contract the whole of `pumpen-core` is written against. Keep the names and signatures below; other task specs rely on them.
- Weights are integer grams and levels are whole numbers ([ADR 0005](../adr/0005-weights-as-integer-grams.md)). The compiler keeps them apart. Records are soft-deleted ([ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md)) and carry `id`, `updated_at`, `deleted_at` ([ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md)).
- `async fn` in traits, no `Send` bounds, no executor crate. The in-memory repository completes at once; tests run futures with a small hand-written `block_on` in `testing.rs`.

## Contract

- `record.rs`: `RecordId(String)` (UUID text, `Ord`, `Hash`, serde transparent); `Timestamp(i64)` (UTC milliseconds) with `to_utc_ymd() -> (i32, u32, u32)`, `to_rfc3339() -> String` (hand-written civil-date math, no date crate) and `days_since(other) -> i64`; `RecordMeta { id, updated_at, deleted_at: Option<Timestamp> }` with `new(id, now)`, `touch(now)`, `soft_delete(now)` (sets both times), `is_deleted()`; `trait Record: Serialize + DeserializeOwned + Clone { const STORE: &'static str; fn meta(&self) -> &RecordMeta; fn meta_mut(&mut self) -> &mut RecordMeta; }`. Records embed `meta` with `#[serde(flatten)]`.
- `record.rs` also holds `pub mod stores` with the store-name constants `PEOPLE="people"`, `GYMS="gyms"`, `EXERCISES="exercises"`, `MACHINES="machines"`, `MACHINE_SETTINGS="machine_settings"`, `PLANS="plans"`, `WORKOUTS="workouts"`, `SETS="sets"`, `SKIPS="skips"`, `APP_SETTINGS="app_settings"` and `ALL: &[&str]`. Every `Record::STORE` uses these.
- `ports.rs`: `trait Clock { fn now(&self) -> Timestamp }`, `trait IdSource { fn new_id(&self) -> RecordId }`, `StoreError`, and `trait Repository<T: Record>` with `get(id)`, `list()` (leaves soft-deleted out), `list_all()` (includes them), `put(&T)`, `soft_delete(id, now)` and `purge_deleted()` (the "Clean up" function).
- `memory.rs`: `InMemoryRepository<T>` implementing `Repository<T>`.
- `testing.rs` (always compiled, so other crates' tests can use it): `FixedClock` (settable), `SeqIdSource` (`id-1`, `id-2`, …) and `block_on`.
- `units.rs`: `Grams(u32)` and `Level(u32)` newtypes with `new`, `get`, `Ord`, serde transparent, and no conversion between them. No arithmetic between a `Grams` and a `Level` compiles (doc-test with `compile_fail`).
- `kinds.rs`: `MachineType { Selectorized, CableTower, PlateLoaded, Other }`, `ExerciseKind { Machine, Dumbbell, Barbell, Other }`, `Measure { Weight, Level }`, all serde `snake_case`.
- `migration.rs`: `FORMAT_VERSION: u32 = 1`, `type StoreData = BTreeMap<String, Vec<serde_json::Value>>`, `MigrationError`, and `convert_to_current(from_version, &mut StoreData) -> Result<(), MigrationError>`. It applies a registered chain of `fn(&mut StoreData)` steps one version at a time. The chain is empty at version 1; a version newer than `FORMAT_VERSION` returns `MigrationError::Newer`. The same chain serves the IndexedDB upgrade and the backup import ([ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md)).

## Acceptance criteria

1. **Given** two records in an `InMemoryRepository`, one soft-deleted, **when** `list()` and `list_all()` are called, **then** `list()` returns only the live one, `list_all()` both. Check: test
2. **Given** a soft-deleted record, **when** `purge_deleted()` runs, **then** it is gone from `list_all()`, live records stay. Check: test
3. **Given** a `RecordMeta`, **when** `touch(now)` and `soft_delete(now)` are called, **then** `updated_at` changes on touch; both `deleted_at` and `updated_at` are set on soft delete. Check: test
4. **Given** a record embedding `RecordMeta` with `#[serde(flatten)]`, **when** it is serialized to JSON, **then** `id`, `updated_at` and `deleted_at` are top-level keys, and it deserializes back equal. Check: test
5. **Given** `Timestamp` values around a leap day and a year end, **when** `to_utc_ymd()` and `to_rfc3339()` are called, **then** they return the correct UTC date and an RFC 3339 string. Check: test
6. **Given** `SeqIdSource` and `FixedClock`, **when** used twice, **then** ids are `id-1`, `id-2` and the clock returns the set time. Check: test
7. **Given** a `Grams` and a `Level`, **when** added in a `compile_fail` doc-test, **then** it does not compile. Check: test
8. **Given** a registered test chain v1 → v2 → v3 and data at v1, **when** `convert_to_current` runs with the current version set to 3, **then** both steps apply in order; data from a newer version returns `Newer`. Check: test

## Out of scope

- Concrete record types (person, set, machine …): each has its own task.
- Unit conversion, display and parsing of weights (the weights task).
- Any browser code. The IndexedDB adapter is its own task.

## Deviations

none
