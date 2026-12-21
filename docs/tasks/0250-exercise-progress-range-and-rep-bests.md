# 0250 – Exercise progress: opens where the data is, best by reps table

| Field | Value |
| --- | --- |
| Issue | #250 |
| Related | [0247 design (E)](0247-past-workouts-and-results-design.md#e-exercise-progress), [0203](0203-exercise-progress-on-hub.md), [0248](0248-core-previous-best-and-rep-bests.md), [0234](0234-ui-calendar-grid-table-and-step-nav.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

The Progress group of an exercise never opens on an empty chart after a pause, and for a weight exercise it answers "what can I lift for 8 reps?" with a small table of the best weight per rep count.

## Context

`Progress` in `pumpen-web/src/screens/exercise.rs` shows the person `Choice`, the best set and est. 1RM `Stat`s, a `LineChart`, the range `Choice` 3 M / 1 Y / All and the metric `Choice`, and "All N sessions". The range signal `prog_range` starts at 0 (3 M), so after three months without the exercise the chart says "No workouts in this range.". The 1RM `Stat` and its caption are wrapped in a raw `<div>`, which [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) does not allow in screens. [0248](0248-core-previous-best-and-rep-bests.md) adds `stats::{range_with_data, rep_bests}`; [0234](0234-ui-calendar-grid-table-and-step-nav.md) adds `Table`.

- **Dependencies:** 0248, 0234.
- **Files:** `pumpen-web/src/screens/exercise.rs` only.

## Design

- **Range with data:** until the owner picks a range on this hub, the range is `range_with_data(person, exercise, sets, now, 2)` for the chosen person (3 M, 1 Y or All); the range `Choice` shows it selected. Once the owner picks a range, that choice holds while the hub is open (also when the person changes), as today. Keep "No workouts in this range." for a range the owner picked that is empty.
- **Best by reps:** weight exercises only. After the chart's `Choice`s and before "All N sessions", a closed `Disclosure` "Best by reps" with a `Table` of columns "Reps" (numeric), "Best" (numeric) and "Date": rows from `rep_bests(person, exercise, sets, 12)`, weight as `kg_text`, date as `date_text(at, false)`; " ★" after the weight when the row's `workout` is the person's newest session of this exercise (the row was set last time). `on_row` opens `Screen::WorkoutDetail(workout)`. Hidden with fewer than 2 rows. Its state (open or closed) lives in a signal next to `sessions_open`.
- **No raw HTML:** replace the `<div>` around the 1RM `Stat` and its caption with `Stack` (gap as small as the component allows). No other tag in `view!`.

## Acceptance criteria

1. **Given** the last two sessions of an exercise 5 months ago, **when** its hub opens, **then** the chart shows 1 Y with both sessions and the `Choice` shows "1 Y". Check: phone
2. **Given** the owner picks "3 M" on that hub, **when** the chart shows, **then** it says "No workouts in this range." and stays on 3 M while the hub is open. Check: phone
3. **Given** sessions within the last 3 months, **when** the hub opens, **then** it opens on 3 M as today. Check: phone
4. **Given** sets 100 kg × 1, 90 kg × 5 and 80 kg × 8, **when** "Best by reps" is opened, **then** it lists 1 / 100 kg, 5 / 90 kg, 8 / 80 kg with their dates; a row opens that workout. Check: phone
5. **Given** a level or duration exercise, or a weight exercise with one rep count only, **when** the hub shows, **then** there is no "Best by reps". Check: phone
6. **Given** 200 % UI size, **when** the table is open, **then** it reflows and nothing scrolls sideways. Check: phone
7. **Given** the screen code, **when** reviewed, **then** `view!` in `exercise.rs` uses only `pumpen-ui` components. Check: review

## Out of scope

- New metrics or ranges, tapping chart points.
- Rep bests for level or duration exercises.
- Changing the rest of the exercise hub.

## Deviations

- `prog_range` became `RwSignal<Option<usize>>`: `None` until the owner picks a range, then `Some(index)`; this is how "once the owner picks" is kept while the hub is open.
- The ★ marks the row whose workout is the person's newest session of the exercise (the last `session_points` entry).
- No new unit test: the logic is in `range_with_data` and `rep_bests` (tested in 0248); the screen only maps and formats.
