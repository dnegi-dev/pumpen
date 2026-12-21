# 0251 – History: month totals and new bests per workout

| Field | Value |
| --- | --- |
| Issue | #251 |
| Related | [0247 design (B)](0247-past-workouts-and-results-design.md#b-history-the-list-as-an-overview), [0202](0202-history-list-and-detail.md), [0236](0236-trends-screen-calendar-and-totals.md), [0232](0232-core-best-events.md), [#218](https://github.com/dnegi-dev/pumpen/issues/218) |

## Goal

The History list answers two questions without a tap: how much the owner trained in each month, and in which workouts he set new bests.

## Context

`pumpen-web/src/screens/history.rs` groups `stats::history_rows` by local month in `groups_view`; each `MenuGroup` header is "December 2026", each row "Tue 15 Dec · Push" (with initials when several people trained) and the value "52 min". `load` reads workouts, sets, plans and people. [0236](0236-trends-screen-calendar-and-totals.md) adds the "Trends" row to this file. [0232](0232-core-best-events.md) adds `stats::best_events(person, workouts, sets, exercises)`.

- **Dependencies:** 0236 (same file), 0232.
- **Files:** `pumpen-web/src/screens/history.rs` only.

## Design

- **Month header:** "December 2026 · 9 workouts · 7 h 50 min": the number of rows in the group and the sum of their `duration_ms`, for the list as filtered. Singular "1 workout". Time as "50 min" below an hour, else "7 h 50 min" (a small helper with a unit test; if 0235 or 0236 already made a public one, reuse it). When only the recent months are shown, a month's header counts its shown rows, which are all of that month.
- **Star per row:** load the exercises too, and compute `best_events` once per person after loading (not per render). For each row, `N` = the number of events whose `workout` is the row's workout, for the filtered person, or for every person with "Everyone". When `N > 0`, the title ends with " · ★ N". The initials (several people) stay before the star.
- **Speed:** `best_events` is one pass per person; log its time next to the existing `console::time` of `load` in debug builds. If History with a year of data gets slower than about 100 ms more than today (assumption), compute the stars after the list has shown, in a second step.

## Acceptance criteria

1. **Given** 9 workouts in December with 7 h 50 min in total, **when** History shows, **then** the December header reads "December 2026 · 9 workouts · 7 h 50 min". Check: phone
2. **Given** the filter on Anna, **when** History shows, **then** the headers count only Anna's workouts. Check: phone
3. **Given** a workout in which Anna set bests on two exercises, **when** History shows it, **then** its title ends with "★ 2"; a workout without bests has no star. Check: phone
4. **Given** "Everyone" and Anna and Ben each set a best in the same workout, **when** shown, **then** the star says 2; with the filter on Ben it says 1. Check: phone
5. **Given** a person's first workout with every exercise, **when** shown, **then** it has no star. Check: phone
6. **Given** a helper for the time text, **when** tested, **then** 50 minutes is "50 min" and 470 minutes is "7 h 50 min". Check: test
7. **Given** 200 % UI size, **when** History shows, **then** headers and titles wrap and nothing scrolls sideways. Check: phone

## Out of scope

- Comparing a month with the month before (Trends does that).
- IndexedDB indexes ([#218](https://github.com/dnegi-dev/pumpen/issues/218)).
- Changing the workout detail.

## Deviations

- The time helper is `duration_text` of `trends.rs` (made `pub(super)`), reused as the spec allows; it uses no-break spaces, so the text is "7 h 50 min" with `\u{a0}`.
- `history.rs` is not the only file: `screens/trends.rs` only changes the visibility of `duration_text`.
- The "Trends" row of 0236 now carries its count in the title ("Trends · 2 this week") instead of a value, because at 200 % the value squeezed the title to "Trend/s".
- The stars are computed in `load`, one `best_events` pass per person; the debug build logs its time as `history bests`. I did not measure a year of data, so the "second step" fallback was not needed or built.
