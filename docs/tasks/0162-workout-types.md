# 0162 – Workout type on plans: fixed categories plus own ones

| Field | Value |
| --- | --- |
| Issue | #162 |
| Related | [0145](0145-plans-list-screen.md), [0044](0044-screen-plan-wizard.md), [0140](0140-navigation-redesign.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

Each plan can have a workout type (for example Push, Pull, Legs). The types come as fixed categories and the owner can add their own, so plans can be grouped and the week templates of [0163](0163-week-plan-templates.md) can name the type of each day.

## Context

`Plan` (`pumpen-core/src/plan.rs`) has a name and steps, no type. New record kinds live in `pumpen-core/src/record.rs` (`stores::ALL`, backup and migration follow it). The plan wizard (`screens/plan.rs`) names the plan on step 0 and the plans list (`screens/plans.rs`) shows saved plans. The menu pattern of [0140](0140-navigation-redesign.md) applies: rows with a summary and a chevron, one job per page, Back/Next bar, a `Dialog` before deleting. Built-in types: Push, Pull, Legs, Upper, Lower, Full body (💭 assumption: this set, in English like the rest of the app). They are constants with stable keys and cannot be renamed or removed. Own types are records in a new store; their names are unique ignoring case, 1 to 30 characters.

## Acceptance criteria

1. **Given** the built-in list, **when** read, **then** it has the six types with stable keys and they are not stored as records. Check: test
2. **Given** a custom type name, **when** it is created, **then** it is stored; an empty, too long or duplicate name (also a built-in name, ignoring case) is refused with a clear error. Check: test
3. **Given** a plan with a type, **when** it is saved and loaded, **then** the type is kept; an old plan without one loads as no type. Check: test
4. **Given** a custom type, **when** it is removed, **then** plans that used it keep no type and no plan breaks. Check: test
5. **Given** the new store, **when** a backup is exported and restored, **then** custom types are included. Check: test
6. **Given** the plan wizard step 0, **when** it opens, **then** the type is a choice of the built-in and own types plus "No type", and a row "Add a type" opens a `Dialog` with a name field. Check: phone
7. **Given** the plans list, **when** a plan has a type, **then** the type shows as the summary of its row. Check: phone
8. **Given** Settings, **when** opened, **then** a row "Workout types" under App lists own types and lets the owner add or remove them, with a `Dialog` before removing. Check: phone
9. **Given** the new screens, **when** compared with Machine and Settings, **then** they use the same components, bar and toast pattern. Check: phone

## Out of scope

- Scheduling types on weekdays.
- Renaming built-in types.
- Filtering the plans list by type.

## Deviations

- The data format version goes from 1 to 2 with an empty conversion step. An existing database only gets the new store `workout_types` through an upgrade, and the upgrade runs only on a version change. Old v1 backups restore (the new store ends up empty). A v2 backup fixture is added to the backup tests.
- A plan stores its type as a key: the built-in key (`push`, `pull`, `legs`, `upper`, `lower`, `full_body`) or the id of an own type. The key of a removed or unknown type counts as no type.
- Removing an own type is a soft delete. The plans that used it are saved without a type at once.
- The plans list row shows the type in front of the exercise count (`Push · 5 exercises`) so the count is not lost.
- Settings has the sub-page "Workout types" (`SettingsPart::WorkoutTypes`); the row's summary is the number of own types (`Built-in` when there are none).
- The add dialog is a shared component of `pumpen-web` (`screens/workout_types.rs`), used by the wizard and by Settings. No new `pumpen-ui` component was needed.
