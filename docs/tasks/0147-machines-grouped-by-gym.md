# 0147 – Machines list grouped by gym, no duplicate scan buttons

| Field | Value |
| --- | --- |
| Issue | #147 |
| Related | [0140](0140-navigation-redesign.md) (design, sections named below), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0129](0129-machines-manage-scanned-machines.md), [0130](0130-machines-scan-submenu-with-name.md), [0142](0142-ui-menu-components.md) |

## Goal

The Machines list is grouped by gym, and scanning has one action only, on the bar.

## Context

Design: 0140, section "Machines". Needs 0142. Files: `screens/machines.rs`, `screens/scan_setup.rs`; shares no file with chain A, so it may run on a second worker. One `MenuGroup` per gym with the gym name as header; rows show name with maker and model as summary. Remove the in-page Scan a machine button (the bar keeps Scan) and the second Start on Scan setup. An empty list keeps its empty state with the action. Model: Haiku.

## Acceptance criteria

1. **Given** machines in two gyms, **when** Machines opens, **then** they are grouped under the gym names. Check: phone
2. **Given** Machines with machines, **when** it opens, **then** the only scan action is the bar's Scan. Check: phone
3. **Given** Scan setup, **when** it opens, **then** the only start action is the bar's Start. Check: phone

## Out of scope

- Changing scanning or the Machine screen.

## Deviations

- A machine whose gym is unknown is grouped under no header, not under an empty one.
- The summary joins maker and model with " · " and leaves out a missing part.
- The `Scan a machine` button stays on the empty state only, so a list with machines has one scan action (the bar's Scan), as the spec's empty-state rule says.
