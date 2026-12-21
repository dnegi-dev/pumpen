# 0235 – Summary: trained today, this week, sets vs last time

| Field | Value |
| --- | --- |
| Issue | #235 |
| Related | [0229 design (A)](0229-tables-and-charts-design.md#a-the-end-of-each-workout), [0201](0201-workout-summary-screen.md), [0202](0202-history-list-and-detail.md), [0231](0231-core-trends-periods-and-totals.md), [0233](0233-ui-bar-list-and-bar-chart.md), [0234](0234-ui-calendar-grid-table-and-step-nav.md) |

## Goal

At the end of a workout, and in the detail of an old one, each person sees which muscle groups they trained, their cardio time, where the workout sits in their week, and set by set how today compares with last time.

## Context

`screens/summary.rs` renders the shared `WorkoutSummary` view (Summary and workout detail): stats, person `Choice`, headline, volume line, facts line and the closed "Exercises" `Disclosure` with one `MenuGroup` per exercise. Its `load` already reads all workouts, sets and exercises (for `bests` and `previous_workout`). [0231](0231-core-trends-periods-and-totals.md) adds `trends::{muscle_split, workout_facts, Period, position_in_period, totals}`; [0233](0233-ui-bar-list-and-bar-chart.md) `BarList`; [0234](0234-ui-calendar-grid-table-and-step-nav.md) `CalendarGrid` and `Table`.

- **Dependencies:** 0231, 0233, 0234.
- **Files:** `pumpen-web/src/screens/summary.rs` only.

## Design

Per chosen person, after the facts line and before the "Exercises" `Disclosure`, as the design's sketch (A):

- **Trained today:** caption "Trained today" and a `BarList` from `muscle_split` of the person's live stopped sets in this workout; names by `muscle::muscle_name` (own groups included); at most 5 rows, the rest summed as "Other"; "Not set" for exercises without muscles; value text "8 sets" / "1 set". Shown only with two or more groups. Load own muscle groups if `load` does not yet.
- **Cardio:** "Cardio 12 min" from `Split.cardio_ms`, only when above 0.
- **This week:** caption "This week" (or "That week" for a workout not in the current week), a one-row `CalendarGrid` of the week of `started_at` (local `day_of` from `js_sys::Date`), marks for days with a workout of this person, a ring on this workout's day, no `on_press`; then "Workout 2 this week · 1 h 40 min" (current week) or "Workout 2 of 4 that week · 3 h 5 min" (past week), from `position_in_period` and `totals`.
- **Sets vs last time:** in each exercise `MenuGroup` of the `Disclosure`, after the existing rows, a `Table` with columns "Set", "Today" and the short date of the compared workout (numeric false). The compared workout is the `previous_workout` used for the change row; without one, the workout of `logging::last_time`. "★" before the number of the best set; "–" for a missing side; with no earlier sets two columns and the caption "First time". Values by the existing `set_text`.
- Hour format "1 h 40 min" above 59 minutes, else "40 min" (a helper with a unit test).

## Acceptance criteria

1. **Given** a push workout with chest, shoulders and triceps sets, **when** the Summary shows, **then** "Trained today" lists them with set counts, most first. Check: phone
2. **Given** a workout with one muscle group only, **when** the Summary shows, **then** no "Trained today" list is shown. Check: phone
3. **Given** a 12-minute bike set, **when** the Summary shows, **then** "Cardio 12 min" shows and the bike is not in the muscle list. Check: phone
4. **Given** the second workout of the week, **when** the Summary shows, **then** the week strip marks both days, rings today, and says "Workout 2 this week". Check: phone
5. **Given** an old workout opened from History, **when** the detail shows, **then** the strip shows that week and "Workout N of M that week". Check: phone
6. **Given** an exercise done before with the same plan, **when** "Exercises" is opened, **then** its table shows today's and that workout's sets side by side with the same date as the change row, and ★ on today's best. Check: phone
7. **Given** an exercise done for the first time, **when** opened, **then** the table has two columns and says "First time". Check: phone
8. **Given** 200 % UI scale and dark mode, **when** the Summary shows, **then** nothing overlaps or scrolls sideways. Check: phone
9. **Given** the screen code, **when** reviewed, **then** `view!` uses only `pumpen-ui` components. Check: review

## Out of scope

- Changing the existing stats, headline, volume line or rows of 0201.
- Tapping a table row (the detail's set list `Dialog` stays the way to fix a set).

## Deviations

- "Trained today" counts "Not set" as a row of its own before the five-row limit, so with six groups the fifth row is "Other".
- The set table reflows to blocks in a container narrower than 22 em (the `Table` component's rule), so at 100 % on 390 px, inside the exercise card, it shows as stacked rows; at 50 % it shows as a table.
- The week strip ring and the mark share one cell for this workout's day (marked and ringed).
