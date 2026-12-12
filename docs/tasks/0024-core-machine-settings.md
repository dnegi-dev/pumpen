# 0024 – Machine settings: typed fields, range-checked values, stepping and resolution

| Field | Value |
| --- | --- |
| Issue | #24 |
| Related | [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [overview §3](../architecture/overview.md#3-scope) |

## Goal

Setting values such as seat 4 or back pad C are valid by construction, can be stepped with +/-, resolve from a per-exercise override or a machine default, and are snapshotted onto every set.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/settings.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md). A field is part of a machine (the machines task embeds `SettingField`), a value belongs to a person and a machine and optionally an exercise.
- Stepping clamps at the range ends and never wraps.

## Contract

- `SettingKind { Number { min: i32, max: i32 }, Letter { min: char, max: char }, OnOff }` with `new_number(min, max)` / `new_letter(min, max)` returning errors for empty or reversed ranges and letters outside `A`–`Z`.
- `SettingValue { Number(i32), Letter(char), On(bool) }` built only through `SettingKind::value_number(i)`, `value_letter(c)`, `value_on(b)` (range checked, wrong kind is an error). `SettingKind::accepts(&SettingValue) -> bool` is used to re-check values read from storage.
- `SettingKind::step(&SettingValue, delta: i32) -> SettingValue` (clamped; on/off toggles for any non-zero delta).
- `SettingField { id: RecordId, name: String, kind: SettingKind, deleted_at: Option<Timestamp> }` with `rename` (id and values stay) and `soft_delete`.
- `MachineSetting` record (`STORE = stores::MACHINE_SETTINGS`): `person`, `machine`, `exercise: Option<RecordId>`, `values: BTreeMap<RecordId, SettingValue>`, `meta`.
- `resolve(fields: &[SettingField], default: Option<&MachineSetting>, exercise_override: Option<&MachineSetting>) -> Vec<ResolvedValue { field: RecordId, value: Option<SettingValue> }>`: override, then default, then `None`. Soft-deleted fields are left out.
- `type SettingSnapshot = BTreeMap<RecordId, SettingValue>` and `snapshot(&[ResolvedValue]) -> SettingSnapshot` (only fields with a value; deleted fields stay if they had a value, so old sets still show them).
- `KeepChoice { Machine, MachineAndExercise, Neither }`, `offered_choices(per_exercise_only: bool) -> Vec<KeepChoice>` (a per-exercise-only machine never offers `Machine`) and `apply_keep(default, exercise_override, field, value, choice, per_exercise_only, ids, clock) -> Result<KeepResult, SettingsError>` returning the records to save. An override holds only the fields that differ.

## Acceptance criteria

1. **Given** seat 1–12 at 12, **when** stepped by +1, **then** it stays 12; at 1 stepped by −1 it stays 1. Check: test
2. **Given** back pad A–F at C, **when** stepped +1 and −1, **then** D and B; at F it stays F. Check: test
3. **Given** an on/off field, **when** stepped, **then** it toggles. Check: test
4. **Given** seat 1–12 and the value 13, and a letter value on a number field, **when** built, **then** both are errors. Check: test
5. **Given** a default {seat 4, pad C} and an override {seat 6} for one exercise, **when** `resolve` runs, **then** seat 6 and pad C; with no override seat 4; with neither `None`. Check: test
6. **Given** a per-exercise-only machine, **when** `offered_choices` and `apply_keep(Machine)` run, **then** `Machine` is not offered and the call is an error; no machine default is ever written. Check: test
7. **Given** `MachineAndExercise` on a field that equals the default, **when** `apply_keep` runs, **then** the override holds only the fields that differ. Check: test
8. **Given** a renamed field and a soft-deleted field, **when** resolved and snapshotted, **then** values stay after rename; the deleted field is left out of `resolve` but stays in an old snapshot. Check: test
9. **Given** a `MachineSetting` with a value serialized and read back, **when** `accepts` is checked, **then** a value outside the stored range is detected. Check: test

## Out of scope

- The machine record that owns the fields (machines task).
- Any screen. The "keep?" question is in the workout screen task.
- Resolving which machine and exercise apply.

## Deviations

- `apply_keep` takes an extra first argument `scope: &SettingScope` (person, machine, optional exercise) and the clock and id source as `&dyn Clock` / `&dyn IdSource`. The contract's argument list has no person, machine or exercise, which a new `MachineSetting` record needs when no default or override exists yet. `KeepResult` holds `default` and `exercise_override`, each `Option<MachineSetting>`.
- `Machine` also removes the field from an existing override, so the new default is not shadowed.
- Added `SettingsError` variants `InvalidRange`, `WrongKind`, `OutOfRange`, `MachineDefaultNotAllowed` and `MissingExercise`.
