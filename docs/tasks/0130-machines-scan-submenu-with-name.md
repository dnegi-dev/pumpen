# 0130 – Machines: scan as a submenu that sets the name first

| Field | Value |
| --- | --- |
| Issue | #130 |
| Related | [#129](0129-machines-manage-scanned-machines.md), [#40](0040-screen-identify-machine.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

Under "Machines" the scan is a submenu in which the owner can type the machine's name before scanning. A new machine then gets that name instead of one made from maker and model.

## Context

- After #129 the screen `Screen::Machines` has a button "Scan a machine" that opens the identify screen at once.
- A new machine gets its name from the name plate (`new_from_name_plate`: "Maker Model") or from the catalog. The owner wants to choose the name themself.
- Files: `nav.rs` (a `Screen::ScanSetup` variant), `screens/mod.rs`, `screens/scan_setup.rs` (new), `app.rs` (one arm), `screens/machines.rs` (the button opens it), `screens/identify.rs` (use the name). The name is handed over in a `thread_local`, like `take_picked_machine`, so `IdentifyIntent` stays `Copy`.

## Contract

- `Screen::ScanSetup`: heading "Scan a machine", a text field "Name (optional)", a short caption "Used when the code is new.", and the choices to start: the existing identify screen with the camera, the photo and the typed number stay as they are. One button "Start" opens `Screen::Identify(IdentifyIntent::Open)`.
- The typed name (trimmed, empty means none) is stored with `set_next_machine_name(Option<String>)` and read once with `take_next_machine_name()` by the identify screen when it starts.
- When the scanned code is **new** (a machine is made or linked-once creates one), the new machine's name is the typed name if it is valid for the gym (`validate_name`), else the generated name. A known machine is just opened and the typed name is dropped. Nothing renames an existing machine.
- In the identify screen's "Make a new machine" form (code linked once) the field "Name" starts with the typed name, so the owner can still change it.
- A name that already exists in the gym shows the `validate_name` error before saving, in the identify screen's usual banner.
- The bottom bar follows ADR 0012 (Back to the list).

## Acceptance criteria

1. **Given** the list screen, **when** "Scan a machine" is tapped, **then** the submenu with the name field opens, and Back returns to the list. Check: phone
2. **Given** the name "Rower" and a new code, **when** the machine is created, **then** it is named "Rower". Check: phone
3. **Given** the name "Rower" and a known code, **when** scanned, **then** the known machine opens and keeps its name. Check: phone
4. **Given** no name typed, **when** a new code is scanned, **then** the name is made as before. Check: phone
5. **Given** a name that another machine of the gym already has, **when** the new machine is created, **then** the error shows and nothing is saved. Check: phone
6. **Given** the hand-over, **when** `take_next_machine_name` is called twice, **then** the second call returns none. Check: test

## Out of scope

- Renaming an existing machine while scanning (the detail screen does that, #129), other identify steps.

## Deviations

- A catalog or copy-from-other-gym machine (the confirm step) gets the typed name when it is valid; when it is not (taken in the gym) the generated name is kept and a banner says why, instead of blocking the save. The "Make a new machine" form blocks with the error, as specified.
- The bottom bar's Next on the submenu is labelled "Start", like the button.
