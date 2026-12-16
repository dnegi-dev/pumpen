# 0175 – Gyms: list, gym hub, machines per gym

| Field | Value |
| --- | --- |
| Issue | #175 |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#screen-map-and-navigation), [0172](0172-core-adapt-plan-to-gym.md), [0174](0174-exercises-library-and-hub.md), [0147](0147-machines-grouped-by-gym.md) |

## Goal

The owner sees his gyms, renames and locates them, sees and adds the machines of each gym (scan, or copy from another gym), moves a misfiled machine, and sees how many plans fit a gym.

## Context

Gyms are created in the first start, in Start workout and in Identify; no screen edits them. `Machine.gym` ties a machine to one gym; `screens/machines.rs` groups machines by gym. Core gets `gym::remove` (soft-deletes the gym and its live machines, refuses the last live gym); `machine::copy_to_gym` and `adapt::fit_plan` come from [0172](0172-core-adapt-plan-to-gym.md). New screens: `Screen::Gyms`, `Screen::Gym(RecordId)`; `Screen::Machines` gets an optional gym filter.

## Acceptance criteria

1. **Given** Home, **when** it opens, **then** the grid shows Plans, Exercises, Machines and Gyms, Gyms with a count. Check: phone
2. **Given** Gyms, **when** it opens, **then** each live gym is a row with its machine count, the last used gym marked "Last used"; Next "New gym" opens a `Dialog` with a name and "Use my position". Check: phone
3. **Given** a gym hub, **when** it opens, **then** rows Name, Location ("Set" / "Not set"), Machines ("14 machines") and Plans here ("3 of 4 plans fit") are shown; Name and Location edit in a `Dialog`. Check: phone
4. **Given** Plans here, **when** tapped, **then** a `Dialog` lists each plan with "fits" or "2 not here", computed with `adapt::fit_plan`, where `Unknown` counts as fitting. Check: test (count) and phone
5. **Given** the Machines row, **when** tapped, **then** the Machines list opens filtered to this gym, its bar's "Scan" scans into this gym, and a row "Copy from another gym" (shown only when another gym has machines) opens a `Dialog` of those machines; picking one saves a copy here with the toast "Copied". Check: phone
6. **Given** a machine's Details, **when** "Gym" is changed in a `Dialog`, **then** the machine moves to that gym. Check: phone
7. **Given** a gym that is not the last one, **when** "Remove gym" is confirmed in a `Dialog` that names its machine count, **then** the gym and its machines are soft-deleted and past workouts still show its name; for the last gym the row is hidden. Check: test (core) and phone
8. **Given** a gym with no machines, **when** its Machines list opens, **then** an `EmptyState` says "No machines here yet. Scan one while you train here." Check: phone

## Out of scope

- Equipment checklists per gym.
- Merging two gyms.

## Deviations

- `gym::remove` did not exist yet, so this PR adds it with `gym::can_remove` and core tests.
- One new generic icon `IconName::Pin` in `pumpen-ui` for the Gyms tile and the Location row.
- Scanning into a gym needs the identify screen to take a wanted gym: `identify::set_next_gym`, read once. Home and the gym screens clear it, so a scan started elsewhere never picks up a stale one.
- A copy gets a free name ("Row 2") when the gym has a machine of that name; a move is refused with a message when the target gym has the name.
- The empty gym list has no Next "New gym" confirmation beyond the dialog; "Use my position" is a switch, and a failed fix adds the gym without a position and says so.
- Location has "Use my position" and "Clear" as buttons of its own `Dialog`; that dialog is the confirmation.
