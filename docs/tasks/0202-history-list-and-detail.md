# 0202 – History list and workout detail

| Field | Value |
| --- | --- |
| Issue | #202 |
| Related | [0193 design](0193-workout-flow-and-results-design.md#history), [0195](0195-core-workout-summary-and-bests.md), [0201](0201-workout-summary-screen.md), [0140](0140-navigation-redesign.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner finds every past workout from Home, filtered to one person if he likes, opens one to see what was done, fixes a wrong set there, and removes a workout logged by mistake.

## Context

Ended workouts are not shown anywhere today. Home (`screens/home.rs`) has the hero Start workout, the 2 × 2 tiles Plans, Exercises, Machines, Gyms and a Settings row. [0195](0195-core-workout-summary-and-bests.md) provides `history_rows`; [0201](0201-workout-summary-screen.md) provides the `WorkoutSummary` view in `screens/summary.rs`. Only edit `nav.rs`, `app.rs`, `screens/mod.rs`, `screens/home.rs`, `screens/summary.rs`, `screens/workout.rs` (to share the fix-a-set `Dialog`) and the new `screens/history.rs`.

## Design

- **Home:** a wide `Tile` "History" right under the hero, detail "Last: Tue · Push", or "No workouts yet". The 2 × 2 grid stays.
- **`Screen::History`:** `PageTitle` "History"; when the phone has more than one person, a `Choice` "Everyone" plus each name; one `MenuGroup` per month (header "December 2026"), newest first; each row: title "Tue 15 Dec · Push" ("Workout" without a plan), value "52 min", and the initials of the people when more than one ("A · B"). A running workout is the first row "Now · Push" and opens the workout. Only the last 3 months are rendered; a row "Show older" renders the rest. Empty states per the design.
- **`Screen::WorkoutDetail(RecordId)`:** the `WorkoutSummary` view with the person chosen in History preselected; in its Exercises `Disclosure`, each exercise row opens a `Dialog` listing that exercise's sets as rows; tapping a set opens the same fix-a-set `Dialog` as in the workout (Save, Remove set, Cancel): move it from `screens/workout.rs` into `screens/summary.rs` as a shared function, and let the workout use it from there; "Open exercise" in that `Dialog` opens the exercise hub. At the end a danger `MenuRow` "Remove workout" opens a `Dialog` "Remove the workout of Tue 15 Dec? Its 41 sets are removed too." with Remove and Cancel; it soft-deletes the workout, its sets and skips, and goes back to History.
- **Speed:** log the time from start of load to first render with `console.time` in debug builds; with a generated year of data (a test helper is enough) record the value on the owner's phone in the PR. If it is above 300 ms, open a follow-up issue for IndexedDB indexes (design, "Staying fast").

## Acceptance criteria

1. **Given** Home, **when** it opens, **then** a wide History tile under the hero shows "Last: …" or "No workouts yet". Check: phone
2. **Given** workouts in two months, **when** History opens, **then** they are grouped by month, newest first, with date, plan and duration. Check: phone
3. **Given** two people, **when** a person is chosen, **then** only workouts with that person's sets are listed and the detail opens with that person. Check: phone
4. **Given** more than 3 months of workouts, **when** History opens, **then** only 3 months are shown and "Show older" shows the rest. Check: phone
5. **Given** a workout detail, **when** a set is fixed or removed, **then** the numbers of the detail update. Check: phone
6. **Given** "Remove workout", **when** confirmed, **then** the workout, its sets and skips are soft-deleted and gone from History, charts and bests; Cancel changes nothing. Check: phone
7. **Given** no workouts, **when** History opens, **then** the empty state with "Start workout" is shown. Check: phone
8. **Given** a running workout, **when** History opens, **then** it is the first row "Now · …" and opens the workout. Check: phone
9. **Given** the PR, **when** reviewed, **then** it states the measured load time with a year of data. Check: review

## Out of scope

- The person page row "Workouts" (design open question 6).
- IndexedDB indexes (follow-up only if measured slow).
- Editing set times.

## Deviations

- The initials of the people ("A · B") are part of the row title, not of its value: `MenuRow` cuts a long value off, and the title wraps instead.
- `Screen::WorkoutDetail(RecordId)` has no person; History keeps the chosen person in a `thread_local` that the detail reads.
- The fix-a-set `Dialog` and its fields moved into `screens/summary.rs` (`FixSetDialog`, `reps_field`, `load_field`); it saves the set itself and reports it through `on_saved`. The workout uses it from there. The detail adds "Open exercise" to it.
- `WorkoutSummary` got the props `person` and `editable`; with `editable` the best-set row of an exercise opens the list of its sets, and the "Remove workout" row and its `Dialog` show at the end.
- The "Now" row is the newest running workout; it shows its running time as the value.
- The measured load time is above 300 ms, so the follow-up issue #218 (IndexedDB indexes) is opened.
