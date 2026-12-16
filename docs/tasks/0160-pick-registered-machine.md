# 0160 – Pick an already scanned machine from a list

| Field | Value |
| --- | --- |
| Issue | #160 |
| Related | [0129](0129-machines-manage-scanned-machines.md), [0147](0147-machines-grouped-by-gym.md), [0044](0044-screen-plan-wizard.md) |

## Goal

When the owner adds a machine to a plan, they can choose it from the list of machines already registered, instead of scanning or typing a code again.

## Context

The plan wizard adds a step through `Screen::Identify(IdentifyIntent::Pick)` (`screens/plan.rs`), whose only entry is the button "Scan or type a machine". The Workout's "Add a machine" uses the same intent. Registered machines are listed on the Machines screen (grouped by gym since [0147](0147-machines-grouped-by-gym.md)). A picked machine goes back to the caller through `take_picked_machine`, the same way a scanned one does. 💭 Assumption: the choice belongs into Identify for the Pick intent, so the plan wizard and the Workout both get it; the list shows the machines of the active gym first.

## Acceptance criteria

1. **Given** the Identify screen with intent Pick, **when** it opens, **then** a choice "Choose from my machines" is offered next to scanning and typing. Check: phone
2. **Given** that choice, **when** it opens, **then** it lists registered machines of the active gym, name with maker and model as summary, and a note when there are none. Check: phone
3. **Given** a machine in the list, **when** it is tapped, **then** it is handed back exactly like a scanned machine, and the plan wizard continues with that machine's exercise choice. Check: phone
4. **Given** the machine has no exercise yet, **when** it is picked, **then** the existing message "has no exercise yet" appears. Check: phone
5. **Given** the intent Open or Link, **when** Identify opens, **then** the choice is not shown. Check: phone
6. **Given** the list, **when** machines of other gyms exist, **then** they are reachable under their gym names or hidden behind a clearly labelled group. Check: phone

## Out of scope

- Searching or filtering the list.
- Changing how scanning, typing or linking works.

## Deviations

- `IdentifyIntent` has only `Open` and `Pick`; there is no `Link` intent, so criterion 5 applies to `Open` only.
- The group of the active gym is headed "This gym"; other gyms are headed by their name ("Other gyms" if the gym is unknown). Rows reuse the Machines screen's `sorted_machines` and `group_by_gym`.
