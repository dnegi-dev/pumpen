# 0284 – Home shows "Continue workout" while a workout runs

| Field | Value |
| --- | --- |
| Issue | #284 |
| Related | [0042](0042-screen-start-workout.md), [0140](0140-navigation-redesign.md) (Home), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

While a workout is running, the hero tile on Home reads "Continue workout" and takes the owner back into that workout, so a second workout is not started by mistake.

## Context

- The hero tile in `crates/pumpen-web/src/screens/home.rs` always says "Start workout" and opens `Screen::StartWorkout`.
- `AppState.active_workout` (`state.rs`) holds the id of the running workout. The app sets it at start-up from the stored workouts (`running_workout`), when a workout starts (`start.rs`) and clears it when the workout ends (`workout.rs`). At start-up the app already opens a running workout directly.
- `Screen::Workout(id)` opens a workout.
- Home is a `Tile` grid from `pumpen-ui`; screens use no HTML tags in `view!`.

## Acceptance criteria

1. **Given** no workout is running, **when** Home is shown, **then** the hero tile reads "Start workout" and opens the start screen as today. Check: phone
2. **Given** a workout is running, **when** Home is shown, **then** the hero tile reads "Continue workout" and carries a detail line with the time the workout started (for example "Started 18:05"), in the time format the app already uses elsewhere. Check: phone
3. **Given** a running workout, **when** the tile is tapped, **then** the workout screen opens on that workout, in the same place as left (current exercise). Check: phone
4. **Given** the tile says "Continue workout", **when** the owner finishes the workout, **then** Home shows "Start workout" again without a reload. Check: phone
5. **Given** a running workout, **when** the owner reaches the start screen by another way, **then** nothing changes there. Check: phone
6. The choice of label, detail and target is a pure function of the running workout id and the start time, with a unit test for both states. Check: test
7. The tile stays one line of label plus at most one detail line at 200 % UI size on 390 px, and Home still fits the screen as in 0222. Check: phone

## Out of scope

- A warning or a way to end a workout that was left running for a long time.
- Blocking the start screen while a workout runs.
- Changes to any other screen or to the data format.

## Deviations

- Criterion 7 was changed by task 0293: the tile label may use two lines at 200 % UI size, centred, whole words together and not clipped.
- Criterion 7 is not met at 200 % UI size on 390 px: "Continue workout" wraps to two lines in the label. The label style lives in the shared `Tile` in `pumpen-ui` (`icon.rs`), which this task does not own, so it is left for a follow-up or a decision on the label.
- `AppState` holds only the running workout's id, so `home.rs` reads the stored workouts (the read Home already makes for the history line) and takes the start time of the running one. `state.rs` is unchanged.
- The clock time uses a small local helper in `home.rs`, as `workout.rs` and `trends.rs` do; their helpers are private, so they are not shared.
