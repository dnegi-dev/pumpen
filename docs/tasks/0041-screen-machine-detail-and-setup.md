# 0041 – Machine screen: weights, setting fields, exercises and raw QR text

| Field | Value |
| --- | --- |
| Issue | #41 |
| Related | [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md) |

## Goal

A machine can be reviewed and set up: its weight list, its setting fields (number, letter, on/off) with ranges, the "per exercise only" flag, its linked exercises, and the raw QR text with a copy action.

## Context

- **Release:** v0.1, wave 4 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#34](./0034-core-machines-and-identification.md), [#31](./0031-ui-input-components-and-wizard.md), [#37](./0037-web-app-shell-and-navigation.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/screens/machine.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Setting fields come from the catalog or from another gym's copy where known, otherwise the user adds them when first needed ([ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md)). A renamed field keeps its values; a removed field is soft-deleted. [ADR 0005](../adr/0005-weights-as-integer-grams.md): a weight list is generated from a start, a step and a count in kg or lb, or entered value by value.
- All validation is core: `WeightList::generate_*`/`from_values`, `SettingKind::new_*`. The screen only combines components and shows errors.
- Replace the stub `pumpen-web/src/screens/machine.rs`; do not edit other screens.

## Sections

- Name and maker/model, the raw QR text (monospace, with a copy action) and machine numbers, exercises linked to the machine (add by picking or creating an exercise), the weight list (generate or enter, preview the first and last values with `format_kg`), setting fields (add with name and kind and range, rename, remove), and the "per exercise only" toggle.

## Acceptance criteria

1. **Given** a new machine, **when** a weight list is generated from 5 kg, step 5 kg, 20 values, **then** the list shows 5 kg … 100 kg and is saved. Check: phone
2. **Given** lb-built stack from 10 lb, step 10 lb, **when** generated, **then** values are 4.5 kg, 9.1 kg, 13.6 kg …. Check: phone
3. **Given** a value-by-value list that is not ascending, **when** saved, **then** the error is shown and nothing is saved. Check: phone
4. **Given** a Number field 1–12 and a Letter field A–F, **when** added, **then** both appear in the field list and can be renamed and removed. Check: phone
5. **Given** the raw QR text, **when** the copy action is tapped, **then** the text is on the clipboard. Check: phone
6. **Given** a field with values that was renamed, **when** its values are checked, **then** they are unchanged. Check: phone
7. **Given** `machine.rs`, **when** it is searched for HTML tags in `view!`, **then** none found. Check: review

## Out of scope

- Per-person setting values (workout screen).
- Merging machines from other phones (v0.2).
- Deleting machines.

## Deviations

- The raw QR text is shown in the regular text style, not monospace: `pumpen-ui` has no monospace text component and `text.rs` belongs to another task. A `Code` variant of `Text` would fix it.
- The "per exercise only" toggle, name and maker/model are shown; the name and maker/model are read-only here (editing was not in the acceptance criteria).
- Value-by-value weights are typed in one field separated by spaces or semicolons (a comma is the decimal mark).
- A new exercise created from this screen gets kind Machine and measure Weight.
- Removing a setting field asks for confirmation in a dialog; the removal is a soft delete, so saved values stay.
- Exercises can be added but not unlinked; the spec lists no remove action.
