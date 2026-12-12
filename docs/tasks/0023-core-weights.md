# 0023 – Weights: lb conversion, machine weight lists, kg display and parsing, defaults

| Field | Value |
| --- | --- |
| Issue | #23 |
| Related | [ADR 0005](../adr/0005-weights-as-integer-grams.md) |

## Goal

All weight arithmetic and formatting is exact integer grams, a machine offers exactly the weights printed on its stack, and new machines get sensible default lists.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/weights.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0005](../adr/0005-weights-as-integer-grams.md) exactly. No `f32` or `f64` appears in any signature or stored value of this module. `Grams`, `Level`, `MachineType` and `ExerciseKind` come from the kernel.
- Because lb amounts can be fractional, lb input is given in thousandths of a pound (`u32`): 10 lb is `10_000`.

## Contract

- `lb_to_grams(lb_thousandths: u32) -> Grams`: integer math, `1 lb = 453.59237 g`, rounded half up to the nearest gram (`10_000` → 4536 g).
- `WeightList` (non-empty, strictly ascending, serde): `from_values(Vec<Grams>) -> Result<_, WeightListError>`, `generate_kg(start, step, count)` and `generate_lb(start_lb_thousandths, step_lb_thousandths, count)`. Each value is computed from the start directly (`start + i × step`), then converted, so rounding never accumulates. `values()`, `contains()`, `next_after(g)`, `prev_before(g)` (for an off-list typed weight these return the next greater / next smaller list value; at the ends they return `None`), `nearest(g)`.
- `format_kg(Grams) -> String`: kg rounded half up to 0.1, with the unit (`4536` → `"4.5 kg"`, `22680` → `"22.7 kg"`). `format_kg_exact(Grams) -> String`: exact kg without unit and without trailing zeros (`61250` → `"61.25"`, `60000` → `"60"`), for the CSV.
- `parse_kg(&str) -> Result<Grams, ParseWeightError>`: accepts `.` or `,` as decimal mark and up to 3 decimals (`"61,25"` → 61250); rejects empty, negative, more than 3 decimals, non-numbers and values above `u32::MAX` grams.
- `default_weights(machine_data: Option<&WeightList>, machine_type: Option<MachineType>, exercise_kind: Option<ExerciseKind>) -> WeightList` in the [ADR 0005](../adr/0005-weights-as-integer-grams.md) order: machine data, then machine type, then exercise kind, then fallback. Defaults: selectorized 5–100 kg step 5; cable tower 2.5–80 kg step 2.5; plate-loaded 10–200 kg step 5; dumbbell 2–50 kg step 2; barbell 20–200 kg step 2.5; fallback 5–150 kg step 5.

## Acceptance criteria

1. **Given** 10 lb, **when** converted, **then** the result is 4536 g. Check: test
2. **Given** a stack of 20 lb steps from 10 lb, 30 values, **when** generated with `generate_lb`, **then** every value equals `lb_to_grams(10_000 + i × 10_000)`, so the 30th is not off by accumulated rounding. Check: test
3. **Given** 4536 g and 22680 g, **when** formatted, **then** `"4.5 kg"` and `"22.7 kg"`; 4550 g gives `"4.6 kg"` (half up). Check: test
4. **Given** `"61,25"`, `"61.25"`, `"0.001"`, **when** parsed, **then** 61250, 61250 and 1 g. Check: test
5. **Given** `""`, `"-5"`, `"1.2345"`, `"abc"`, **when** parsed, **then** each is an error. Check: test
6. **Given** 61250 g, **when** `format_kg_exact` runs, **then** `"61.25"`. Check: test
7. **Given** a list [5, 10, 15] kg and a typed 12 kg, **when** `next_after` and `prev_before` run, **then** 15 kg and 10 kg; `next_after(15 kg)` is `None`. Check: test
8. **Given** an unsorted or duplicate value list, **when** `from_values` runs, **then** it is rejected. Check: test
9. **Given** no machine data, `Selectorized` and `Dumbbell`, **when** `default_weights` runs, **then** the selectorized list is used; with machine data present that wins; with nothing the fallback is used. Check: test

## Out of scope

- Levels as a measure (they are only a newtype).
- An lb display: the UI shows kg only.
- Assisted and bodyweight exercises (open in [ADR 0005](../adr/0005-weights-as-integer-grams.md)).

## Deviations

No change to a Contract name. Choices the spec left open:

- `generate_kg(start, step, count)` takes `start` and `step` as `Grams`. A kg value in grams is exact, so no rounding is needed.
- `nearest(g)` returns `Grams`, not an `Option`, because a list is never empty. A tie goes to the smaller value.
- `parse_kg` ignores spaces at the start and end. It rejects a missing digit on either side of the decimal mark (`5.`, `.5`) and a leading `+`.
- `WeightListError` has the variants `Empty`, `NotStrictlyAscending { index }` and `OutOfRange` (a generated value does not fit in `u32`). Deserializing a `WeightList` runs the same check.
