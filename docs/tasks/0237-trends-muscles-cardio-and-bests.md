# 0237 – Trends: muscles, cardio and new bests

| Field | Value |
| --- | --- |
| Issue | #237 |
| Related | [0229 design (B3, B5)](0229-tables-and-charts-design.md#b-trends-weeks-and-months), [0236](0236-trends-screen-calendar-and-totals.md), [0231](0231-core-trends-periods-and-totals.md), [0232](0232-core-best-events.md) |

## Goal

On Trends the owner also sees what he trained in the chosen week or month per muscle group, what he left out compared with the weeks before, his cardio time, and the bests he set in that period.

## Context

[0236](0236-trends-screen-calendar-and-totals.md) built `screens/trends.rs` with the period, calendar, stats and bars, and left a marked place after the bars. [0231](0231-core-trends-periods-and-totals.md) has `muscle_split`, `not_trained` and `cardio_ms`; [0232](0232-core-best-events.md) has `stats::best_events`.

- **Dependencies:** 0236, 0232.
- **Files:** `pumpen-web/src/screens/trends.rs` only.

## Design

Per the design's sketch, for the chosen person and period:

- **Cardio:** under the stats, "Cardio 1 h 20 min" from `totals(...).cardio_ms`, only above 0; for a past period with a change against the period before ("↑ 15 min").
- **Muscles:** caption "Muscles", a `BarList` from `muscle_split` of the person's live stopped sets in the period (every group with sets, names by `muscle::muscle_name`, "Not set" last). Load own muscle groups if not yet loaded. Place: after the stats, before the bars.
- **Not trained:** for a past period only, Text "Not trained: Calves, Hamstrings" from `not_trained(..., lookback 4)`; hidden when empty.
- **New bests:** after the bars, a closed `Disclosure` "New bests (N)" with a `Table` "Date | Exercise | Best" (Best as `set_text` with "★ " in front), rows from `best_events` whose `at` falls in the period, oldest first; `on_row` opens the workout detail for this person. Hidden when N is 0. `best_events` is computed once per person, not per period.
- Empty period: no muscles, no cardio, no bests.

## Acceptance criteria

1. **Given** a week with chest, back and quads sets, **when** Trends shows it, **then** "Muscles" lists them with set counts, most first. Check: phone
2. **Given** bike sets of 80 minutes in the week, **when** shown, **then** "Cardio 1 h 20 min" shows and the bike is not in "Muscles". Check: phone
3. **Given** calves trained in one of the four weeks before but not in the chosen past week, **when** shown, **then** "Not trained: Calves" shows; **given** the current week, **then** no such line. Check: phone
4. **Given** two bests in the month, **when** "New bests (2)" is opened, **then** the table lists both with date, exercise and best set; a row opens that workout. Check: phone
5. **Given** a period without bests, **when** shown, **then** no "New bests" section. Check: phone
6. **Given** 200 % UI scale, **when** the bests table shows, **then** its rows reflow and nothing scrolls sideways. Check: phone

## Out of scope

- A chart of bests over time (bests of different exercises share no unit).
- Volume per muscle group.

## Deviations

- `set_text` is copied into `trends.rs` (it is private in `summary.rs`, which another task owns), with its `clock_text`.
- The cardio change reads "Cardio 20 min · ↓ 20 min vs week before" in one line, with the same wording as the stats.
- A muscle key that is neither built-in nor an own group is shown as its key.
- `best_events` runs once per person in `load`, and `Loaded` also keeps all sets and exercises so period changes recompute from memory.
