# 0236 – Trends screen: periods, calendar, totals and bars

| Field | Value |
| --- | --- |
| Issue | #236 |
| Related | [0229 design (B)](0229-tables-and-charts-design.md#b-trends-weeks-and-months), [0247 design (D)](0247-past-workouts-and-results-design.md#d-trends-weeks-and-months), [0202](0202-history-list-and-detail.md), [0231](0231-core-trends-periods-and-totals.md), [0233](0233-ui-bar-list-and-bar-chart.md), [0234](0234-ui-calendar-grid-table-and-step-nav.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

From History the owner opens Trends and sees, for one person and one week or month at a time, the days he trained, how many workouts and how much time that was compared with the period before, and the last 12 periods as a bar chart; a marked day opens that workout.

## Context

History (`screens/history.rs`) lists workouts by month and has a person `Choice` whose choice it keeps in the `thread_local` `CHOSEN`. Screens are registered in `nav.rs` (`Screen`), `app.rs` and `screens/mod.rs`. Date helpers `date_text`, `minutes_text` and `volume_text` are in `screens/summary.rs` (read, do not edit; copy a helper into `trends.rs` if it is private).

- **Dependencies:** 0231, 0233, 0234.
- **Files:** `pumpen-web/src/nav.rs`, `app.rs`, `screens/mod.rs`, `screens/trends.rs` (new), `screens/history.rs`.

## Design

- **History:** a `MenuGroup` with one `MenuRow` "Trends" above the month groups, value "3 this week" / "1 this week" / "None this week" for the chosen filter (everyone or one person), counted from `history_rows` rows whose local day is in the current week. Hidden when there is no finished workout. Opens `Screen::Trends`.
- **`Screen::Trends`**, tap bar with Back only. `PageTitle` "Trends", overline the person's name. A `Choice` of people (with a live stopped set) when more than one; default History's chosen person, else the active person, else the first. A `Choice` "Week | Month" (default Week). A `StepNav` whose label is "14 – 20 Dec 2026" or "December 2026"; previous stops at the period of the person's first workout, next at the current period.
- **Calendar:** `CalendarGrid` with Monday-first headers "M T W T F S S"; a week is one row; a month is padded to whole weeks with muted days of the neighbour months. Marked days from `trained_days`; ring on today; future days muted; a marked day is a button: one workout opens `Screen::WorkoutDetail(id)` (setting History's chosen person first, as History does), more than one opens a `Dialog` listing them as `MenuRow`s.
- **Headline:** two `Stat`s, "3 workouts" and "2 h 36 min" from `totals`. For a past period, change against the previous period with `Trend` and the text "1 vs week before" / "12 min vs month before"; for the current period no change.
- **Bars:** caption "Last 12 weeks" / "Last 12 months"; `BarChart` of `periods_back(selected, 12)`, the selected period `selected`, the current period `partial`; caption text "This week: 3 workouts"; x labels the first and last period's short date; a `Choice` "Workouts | Time | Volume" (Volume only when the person has a weight set in the 12 periods); summary sentence such as "Workouts per week, 12 weeks from 15 Sep to 14 Dec, 0 to 4, this week 3".
- **Tap a bar** (amended by [0247](0247-past-workouts-and-results-design.md#d-trends-weeks-and-months)): `BarChart`'s `on_select` selects that period, exactly as stepping there with `StepNav` would; the 12 bars stay while the selected period is among them, else they end with the selected period.
- **Empty period:** Text "No workouts this week." under the headline.
- **Loading:** read workouts, sets, exercises, people once; compute facts once per person; changing period or Choice recomputes from memory. "Loading…" until read.
- Leave a marked place (a comment) after the bars for 0237's sections.

## Acceptance criteria

1. **Given** finished workouts, **when** History opens, **then** a "Trends" row shows how many workouts this week; without workouts it is hidden. Check: phone
2. **Given** Trends, **when** it opens, **then** the current week of the chosen person shows with marks on trained days and a ring on today. Check: phone
3. **Given** "Month", **when** chosen, **then** the calendar shows the month in whole Monday-first weeks and the bars show 12 months. Check: phone
4. **Given** the previous button, **when** tapped, **then** the week before shows with its numbers and change arrows; at the first period it is disabled; at the current period next is disabled. Check: phone
5. **Given** the current week, **when** shown, **then** the stats have no change arrow. Check: phone
6. **Given** a marked day, **when** tapped, **then** the workout detail of that day opens for this person. Check: phone
7. **Given** two people, **when** the other is chosen, **then** calendar, stats and bars are theirs. Check: phone
8. **Given** a workout at 00:30 local time on Monday, **when** the week shows, **then** it is marked on Monday. Check: phone
9. **Given** the bar chart, **when** the 3rd bar is tapped, **then** calendar, stats and caption show that period and the bar has the ▲ mark; the bars do not move. Check: phone
10. **Given** 200 % UI scale and dark mode on a 390 px screen, **when** Trends shows, **then** nothing overlaps or scrolls sideways; the page scrolls. Check: phone
11. **Given** the screen code, **when** reviewed, **then** `view!` uses only `pumpen-ui` components. Check: review

## Out of scope

- Muscles, cardio and bests on Trends (task 0237).
- A Home tile or Home change.
- IndexedDB indexes ([#218](https://github.com/dnegi-dev/pumpen/issues/218)).

## Deviations

- The "Trends" row in History is hidden when the chosen filter has no finished workout (not only when there is none at all), as Trends would be empty for that person.
- The list of workouts of a day with more than one is a `Dialog` of buttons "00:30 · 55 min" (time and duration), not `MenuRow`s: rows broke their title letter by letter at 200 %.
- The bar summary sentence names the range and the lowest and highest bar; the selected period and its value are in the bar caption instead.
- The people `Choice` lists only people who have a finished workout; Trends shows "No workouts yet" when nobody has.
- Local days come from the phone's `Date` (`local_day` in `trends.rs`), so the core stays free of time zones.
