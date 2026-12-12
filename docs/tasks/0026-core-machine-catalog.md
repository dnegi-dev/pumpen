# 0026 – Built-in machine catalog: makers, models, QR patterns and matching

| Field | Value |
| --- | --- |
| Issue | #26 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [overview §6.2](../architecture/overview.md#62-machine-identification) |

## Goal

pumpen ships a small offline catalog of makers and models that can pre-fill a new machine, and a QR text can be matched against known patterns.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/catalog.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md): the catalog is Rust tables in `pumpen-core`, starting with the makers Technogym and gym80. A model has a name, a type of exercise and a default weight list; QR patterns are added once a maker's format is known. It grows by PR.
- **Honest data only.** Add a model or a QR pattern only if you can back it with an official maker page, quoted as a source comment next to the entry. If you cannot, the table stays empty for that maker. The mechanism and its tests matter more than the number of entries. Never invent a QR format.
- The catalog uses its own plain data types (grams, ranges as integers and chars), so it needs no other task. The machines task converts a match into a `Machine`.

## Contract

- `Catalog` with `Catalog::builtin() -> &'static Catalog` and `Catalog::from_tables(makers, models, patterns)` for tests.
- `CatalogModel { maker, name, machine_type: MachineType, exercise_kind: ExerciseKind, exercise_name: &str, weights: Option<CatalogWeights { start_g: u32, step_g: u32, count: u32 }>, setting_fields: &[CatalogField { name, kind: CatalogKind }], per_exercise_only: bool }`, with `CatalogKind { Number { min: i32, max: i32 }, Letter { min: char, max: char }, OnOff }`.
- `QrPattern { maker, model, rule: Exact(&str) | Prefix(&str) }`.
- `makers() -> Vec<&str>`, `models_of(maker) -> Vec<&CatalogModel>`, `search_models(maker, query) -> Vec<&CatalogModel>` (case-insensitive substring), `find_by_code(text: &str) -> Option<&CatalogModel>` (text is trimmed first, matching is case-sensitive, an `Exact` rule beats a `Prefix` rule, the longest prefix wins).

## Acceptance criteria

1. **Given** a test catalog with an exact and two prefix rules, **when** `find_by_code` runs, **then** exact beats prefix, the longer prefix beats the shorter, and no match is `None`. Check: test
2. **Given** `"  ABC-123  "` and `"abc-123"` against the pattern `ABC-123`, **when** matched, **then** the first matches (trimmed), the second does not (case-sensitive). Check: test
3. **Given** `search_models("Technogym", "press")`, **when** run on a test catalog, **then** it returns models whose name contains "press", ignoring case. Check: test
4. **Given** every entry of the built-in catalog, **when** a consistency test runs, **then** weights have `count > 0`, `step_g > 0`; number ranges are not reversed; letter ranges are `A`–`Z` and ascending; model names are unique per maker; `Technogym` and `gym80` are listed as makers. Check: test
5. **Given** each built-in model or pattern, **when** its source comment is read, **then** it names an official source, or the table is empty. Check: review

## Out of scope

- Turning a match into a machine (machines task).
- Machine photos or manuals.
- Fetching anything from the network.

## Deviations

none. The built-in model and QR tables are empty: no official maker page for a model or a QR format could be verified, so none was invented (AC 5 allows empty tables). `Technogym` and `gym80` are listed as makers. Contract strings are `&'static str` so tables can be `const`.
