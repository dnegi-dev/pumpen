# 0129 – Machines: manage machines that are already scanned

| Field | Value |
| --- | --- |
| Issue | #129 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [#41](0041-screen-machine-detail-and-setup.md) |

## Goal

The Home tile "Machines" opens a list of every machine that was scanned or created, so the owner can open, rename and remove them. Today the tile opens the scan step, and a machine can only be reached by scanning it again.

## Context

- `Screen::Identify(IdentifyIntent::Open)` is what the tile opens now. The machine detail screen (`Screen::Machine(id)`) can set up weights, fields and exercises, but cannot rename or remove the machine.
- Machines are records with `gym`, `name` and soft delete (`meta.soft_delete`). Names of machines need no uniqueness beyond what `validate_name` already gives within a gym.
- Files: `pumpen-web/src/nav.rs` (a `Screen::Machines` variant), `screens/mod.rs`, `screens/machines.rs` (new), `app.rs` (one arm), `screens/home.rs` (the tile opens `Screen::Machines`), `screens/machine.rs` (rename and remove). The scan stays reachable from the new screen through a button "Scan a machine" that opens `Screen::Identify(IdentifyIntent::Open)` for now; task #130 turns it into a submenu.

## Contract

- `Screen::Machines`: a page with the heading "Machines", the live machines sorted by gym name, then machine name. Each row shows the name, with the gym name as the second line, and opens `Screen::Machine(id)`. With no machines a short text says so.
- A button "Scan a machine" at the bottom opens the scan.
- The bottom bar follows ADR 0012 (Back to Home; Next is the scan).
- On the machine detail screen: a field "Name" with Save (validated by `validate_name` against the machines of the same gym, excluding itself) and a button "Remove machine". Remove asks in a `Dialog` first ("Remove this machine? Logged sets keep their history.", naming the machine) and then soft-deletes the machine and goes back.
- A removed machine no longer shows in the list, in the plan wizard or in identification. If the code of a removed machine is scanned again the existing identify rules apply (the code is unknown again).

## Acceptance criteria

1. **Given** scanned machines in two gyms, **when** the Home tile "Machines" is tapped, **then** the list shows them sorted by gym, then name, with the gym below each name. Check: phone
2. **Given** the list, **when** a machine is tapped, **then** its detail screen opens, and Back returns to the list. Check: phone
3. **Given** the detail screen, **when** the name is changed to one that another machine of the gym already has, **then** the error text shows and nothing is saved. Check: phone
4. **Given** the detail screen, **when** Remove machine is tapped, **then** a `Dialog` asks, and confirming removes it from the list. Cancelling changes nothing. Check: phone
5. **Given** no machines, **when** the list opens, **then** it shows a hint and the scan button. Check: phone
6. **Given** the sorting rule, **when** machines are given, **then** a helper returns them by gym name and then machine name, ignoring case and removed ones. Check: test

## Out of scope

- The scan submenu with the name field (#130), moving a machine to another gym, restoring removed machines, changing the plan wizard's picker.

## Deviations

- `pumpen-core/src/machine.rs` got `impl Named for Machine` (4 lines), because `validate_name` needs it and the orphan rule forbids the impl in `pumpen-web`.
- The bottom bar's Next is labelled "Scan" (the button at the bottom keeps "Scan a machine").
