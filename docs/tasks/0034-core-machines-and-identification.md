# 0034 – Machines and identification: identifiers, lookup order, link once, name plate

| Field | Value |
| --- | --- |
| Issue | #34 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [overview §6.2](../architecture/overview.md#62-machine-identification) |

## Goal

A scanned QR text or a typed machine number is turned into a known machine, a copy of one from another gym, a catalog pre-fill, or a request to link it once.

## Context

- **Release:** v0.1, wave 3 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#23](./0023-core-weights.md), [#24](./0024-core-machine-settings.md), [#25](./0025-core-people-gyms-exercises.md), [#26](./0026-core-machine-catalog.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/machine.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) and [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md). The lookup order below is from [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md). QR text and machine number are different identifiers: a typed number only matches number identifiers, a QR text only matches QR identifiers.
- The catalog task's types are plain data; this task converts a catalog match into weights ([ADR 0005](../adr/0005-weights-as-integer-grams.md)) and setting fields ([ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md)) with fresh ids from an `IdSource`.
- The machine screen shows the raw QR text so the catalog can grow by PR; the machine keeps it exactly as decoded.

## Contract

- `Identifier { QrText(String), Number(String) }`, `Identifier::normalized(self)`: QR text is trimmed and otherwise exact; number is trimmed and compared ignoring case (`equals_normalized`).
- `Machine` (`STORE = stores::MACHINES`): `gym: RecordId`, `name`, `maker: Option<String>`, `model: Option<String>`, `machine_type: MachineType`, `exercises: Vec<RecordId>`, `identifiers: Vec<Identifier>`, `weights: WeightList`, `setting_fields: Vec<SettingField>`, `per_exercise_only: bool`, `aliases`, `meta`.
- `Scanned { Qr(String), Number(String) }` and `identify(input, active_gym: &RecordId, machines: &[Machine], catalog: &Catalog, ids: &dyn IdSource, clock: &dyn Clock) -> Identification` where `Identification { Known(RecordId), CopyFromOtherGym(MachineDraft), FromCatalog(MachineDraft), LinkOnce }`. Order: (1) a live machine in the active gym with this identifier is `Known`; (2) a QR text that belongs to a live machine in another gym gives a draft copied from it (maker, model, exercises, weights, fields with new ids; no identifiers of the other gym except this QR text); (3) a QR text that matches the catalog gives a draft filled from the catalog; (4) otherwise `LinkOnce`.
- `MachineDraft { machine: Machine }` is not saved yet: the screen confirms it. `link_identifier(machine, identifier, others_in_gym) -> Result<Machine, LinkError>` (error if another live machine in the same gym already has it). `new_from_name_plate(gym, maker, model, catalog, ids, clock) -> Machine` names it `"Maker Model"` and fills type, exercise kind and weights from a catalog model when found, else defaults from `default_weights`.

## Acceptance criteria

1. **Given** a machine with QR text `X1` in gym A and the active gym A, **when** `identify(Qr(" X1 "))` runs, **then** `Known`. Check: test
2. **Given** machine number `12` in gym A and a typed `" 12"`, and number `a7` with typed `A7`, **when** `identify` runs, **then** `Known` for both (trimmed, case-insensitive). Check: test
3. **Given** a QR text `X1` that only exists in gym B, **when** `identify` runs with active gym A, **then** `CopyFromOtherGym` with the maker, model, weights and fields of B's machine, new ids and gym A. Check: test
4. **Given** a typed number `12` that only exists in gym B, **when** `identify` runs, **then** `LinkOnce` (numbers are not matched across gyms). Check: test
5. **Given** a QR text matching a catalog pattern, **when** `identify` runs, **then** `FromCatalog` with weights and fields from the catalog model. Check: test
6. **Given** an unknown text, **when** `identify` runs, **then** `LinkOnce`. Check: test
7. **Given** a soft-deleted machine with the identifier, **when** `identify` runs, **then** it is ignored. Check: test
8. **Given** an identifier already on another live machine in the gym, **when** `link_identifier` runs, **then** `LinkError`. Check: test
9. **Given** maker "Technogym" and model "Selection 700" not in the catalog, **when** `new_from_name_plate` runs, **then** the name is `"Technogym Selection 700"` and weights come from the fallback defaults. Check: test

## Out of scope

- Scanning and camera (camera and image task, identify screen).
- Copying catalog data into the catalog (its own task).
- Matching machines across phones (v0.2).

## Deviations

- `Machine.exercises` is empty in a catalog draft and in `new_from_name_plate`. The catalog only has an exercise name, and exercise records are created by the screen tasks ([#40](0040-screen-identify-machine.md), [#41](0041-screen-machine-detail-and-setup.md)), not by this task. A copy from another gym keeps the source's exercise ids.
- `link_identifier` returns `LinkError::AlreadyLinked(RecordId)` (the other machine's id) and ignores machines of other gyms and the machine itself. Linking an identifier the machine already has is not an error.
- `new_from_name_plate` also copies setting fields and `per_exercise_only` from a catalog model when one matches (maker and model, ignoring case). Without a match the machine type is `Other`.
- Added a `Display` and `Error` impl for `LinkError`, and `Serialize`/`Deserialize` for `Identifier` and `Machine`.
