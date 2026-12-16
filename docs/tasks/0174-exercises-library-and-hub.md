# 0174 – Exercises: library list, new exercise, exercise hub

| Field | Value |
| --- | --- |
| Issue | #174 |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#screen-map-and-navigation), [0171](0171-core-muscle-groups-and-exercise-attributes.md), [0173](0173-core-starter-exercise-suggestions.md), [0140](0140-navigation-redesign.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner creates and edits exercises without a machine, says what each trains, and links it to machines from the exercise's side. Exercises created on a machine show up here too.

## Context

Today an exercise can only be created on a machine's Exercises sub-page (`screens/machine/exercises.rs`). Home (`screens/home.rs`) has tiles Machines and Plans. Screens follow the hub pattern of [0140](0140-navigation-redesign.md): `MenuGroup`/`MenuRow` with summary and chevron, one primary action on the bar, edits in a `Dialog`, `Toast` "Saved". `screens/workout_types.rs` shows the shared choice-plus-add-dialog pattern to copy for muscle groups (`screens/muscle_groups.rs`). New screens: `Screen::Exercises`, `Screen::ExerciseNew`, `Screen::Exercise(RecordId)`.

## Acceptance criteria

1. **Given** Home, **when** it opens, **then** the grid under the hero shows Plans, Exercises and Machines (Gyms follows in 0175), Exercises with a count ("No exercises yet", "1 exercise", "24 exercises"). Check: phone
2. **Given** exercises with muscles, **when** Exercises opens, **then** they are grouped by primary muscle in the built-in order, own groups after, "Not set" last; each row shows kind and the number of machines ("On 2 machines", "No machine yet"); the bar's Next is "New exercise". Check: test (grouping) and phone
3. **Given** no exercises, **when** Exercises opens, **then** an `EmptyState` explains where exercises come from and offers "New exercise". Check: phone
4. **Given** more than 15 exercises, **when** the list opens, **then** a filter field is shown on top and narrows the rows by name ignoring case; with 15 or fewer it is not shown. Check: test and phone
5. **Given** New exercise, **when** the owner types "ben", **then** suggestions from the starter list appear; picking one fills name, muscles, kind and measure; Next "Save" validates the name (unique, 1 to 60 characters) and opens the new exercise's hub. Check: phone
6. **Given** an exercise hub, **when** it opens, **then** rows Details, Trains and Types show summaries; Types shows "(auto)" when derived from the primary muscle; each row opens a `Dialog`; Trains offers built-in and own muscle groups (up to three, first is primary) and "Add a muscle group". Check: phone
7. **Given** the hub's group "On machines", **when** it shows, **then** each linked live machine is a row with its gym as summary; tapping offers "Open machine" and "Unlink" (asks first); "Add to a machine" opens Identify(Pick) and links the picked machine. Check: phone
8. **Given** "Remove exercise", **when** tapped, **then** a `Dialog` names how many plans and machines use it, and Remove soft-deletes it. Check: phone
9. **Given** a "Not set" group whose names match starter suggestions, **when** "Fill in N from suggestions" is tapped and confirmed in a `Dialog` that lists them, **then** only empty muscle fields are filled. Check: phone
10. **Given** the new screens, **when** inspected, **then** they use only `pumpen-ui` components and no HTML tags in `view!`; a missing generic component (for example a suggestion list) is added to `pumpen-ui` first. Check: test (clippy, review)

## Out of scope

- The Gyms tile and screens ([0175](0175-gyms-list-and-hub.md)).
- Managing own muscle groups in Settings ([0176](0176-settings-muscle-groups.md)).
- Exercise history.

## Deviations

- No new `pumpen-ui` component: the starter suggestions are `MenuRow`s in a `MenuGroup` under the name field.
- One extra file, `screens/multi_pick.rs`: a dialog that picks several rows (what an exercise trains, its types). It only combines `pumpen-ui` components, like `AddTypeDialog` in `workout_types.rs`.
- At three muscles, tapping a fourth does nothing; the hint in the dialog says "Up to three".
- The Types dialog has an "Automatic" row that clears the owner's types and saves.
