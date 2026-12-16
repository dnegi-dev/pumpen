# 0176 – Settings: own muscle groups

| Field | Value |
| --- | --- |
| Issue | #176 |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#screen-map-and-navigation), [0171](0171-core-muscle-groups-and-exercise-attributes.md), [0174](0174-exercises-library-and-hub.md), [0162](0162-workout-types.md) |

## Goal

The owner sees his own muscle groups in one place and removes one he no longer needs, the same way as own workout types.

## Context

Settings has the sub-page Workout types (`SettingsPart::WorkoutTypes` in `nav.rs`, `screens/settings.rs`). Own muscle groups can already be added from the Trains dialog of an exercise; the shared choice and add dialog live in `screens/muscle_groups.rs` ([0174](0174-exercises-library-and-hub.md)). This task adds `SettingsPart::MuscleGroups` next to Workout types.

## Acceptance criteria

1. **Given** Settings, **when** it opens, **then** the App group has a row "Muscle groups" with the summary "Built-in" or "2 own". Check: phone
2. **Given** the sub-page, **when** it opens, **then** the built-in groups are listed read-only, own groups below with a row "Add a muscle group". Check: phone
3. **Given** an own group used by exercises, **when** it is tapped and Remove is confirmed in a `Dialog` that says how many exercises use it, **then** it is removed from them and from the list, with the toast "Removed". Check: phone

## Out of scope

- Renaming built-in groups; changing their default types.

## Deviations

- Each own group's row shows how many exercises use it ("Not used", "2 exercises"), next to the remove button, so the question is not a surprise.
- The row summary "Built-in" / "2 own" reuses `types_summary`, now shared with Workout types.
