# 0201 – Summary after a workout

| Field | Value |
| --- | --- |
| Issue | #201 |
| Related | [0193 design](0193-workout-flow-and-results-design.md#summary-after-a-workout), [0195](0195-core-workout-summary-and-bests.md), [0198](0198-ui-line-chart-and-stat.md), [0200](0200-workout-fix-a-set-and-finish.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

Right after finishing, each person sees how long they trained, what they did, the total that fits their exercises, their new bests, and how it compares to the last time they did this plan, with the details one tap away.

## Context

After [0200](0200-workout-fix-a-set-and-finish.md), `Ctx::finish` in `screens/workout.rs` ends the workout and replaces the screen with Home. [0195](0195-core-workout-summary-and-bests.md) provides `summarize`, `bests`, `previous_workout` and `compare`; [0198](0198-ui-line-chart-and-stat.md) provides `Stat`. Screens are registered in `nav.rs` (`Screen`), `app.rs` and `screens/mod.rs`. Only edit those files, `screens/workout.rs`, and the new `screens/summary.rs`.

## Design

- `Screen::Summary(RecordId)` in `nav.rs`, rendered by `screens/summary.rs`.
- `screens/summary.rs` exports a `pub fn WorkoutSummary(workout: RecordId, #[prop(optional)] person: Option<RecordId>)` view that [0202](0202-history-list-and-detail.md) reuses for the workout detail, and the `View` for the screen.
- The view loads the workout, people, exercises, plan, gym, and all sets and skips once; computes `summarize`, then for each person `bests` against their earlier sets and `compare` with `previous_workout`.
- Layout per the design: `PageTitle` (plan name or "Workout", overline the date and gym); two `Stat`s (duration, sets with "N people"); a `Choice` of people when more than one, the active person first; for the chosen person a headline ("★ 2 new bests" or "First time with 3 exercises" or nothing), the volume line with the change ("4 250 kg volume · ↑ 6 % vs 8 Dec"), "6 of 6 exercises · 18 sets · 48 min" (with ", 1 skipped"); a closed `Disclosure` "Exercises" with a `MenuGroup` row per exercise: title the name, value the best set and the total, "★ Best" before a best, and the change ("↓ 5 kg vs 8 Dec") when there is a comparison.
- Weight in kg without decimals for volume ("1 920 kg"), and with `format_kg` for loads; durations as m:ss or "52 min".
- Bar: Next "Done" → `replace(Screen::Home)`; Back hidden. In `workout.rs`, `finish` replaces the workout with `Screen::Summary(id)` instead of Home.

## Acceptance criteria

1. **Given** a finished workout, **when** it is confirmed, **then** the Summary opens, and system back does not return to the workout. Check: phone
2. **Given** two people, **when** the Summary shows, **then** a `Choice` switches between them and each sees their own numbers. Check: phone
3. **Given** a new heaviest weight on leg press, **when** the Summary shows, **then** the headline counts it and the exercise row says "★ Best 82.5 kg × 3". Check: phone
4. **Given** the same plan done before, **when** the Summary shows, **then** the volume line and rows say the change in words with an arrow; without a plan no comparison is shown. Check: phone
5. **Given** only Level and Duration exercises, **when** the Summary shows, **then** no volume line appears and the rows show level and times. Check: phone
6. **Given** the Summary, **when** it opens, **then** the Exercises `Disclosure` is closed. Check: phone
7. **Given** "Done", **when** tapped, **then** Home opens. Check: phone
8. **Given** the screen code, **when** reviewed, **then** `view!` uses only `pumpen-ui` components (ADR 0010). Check: review

## Out of scope

- History and the workout detail ([0202](0202-history-list-and-detail.md)).
- Sharing the summary.

## Deviations

- Each exercise is its own `MenuGroup` (header: the name) with a row for the best set and the total, and a second row for the change against last time. A single row with the name as title would cut the value, because `MenuRow` limits it to 55 % of the width.
- The headline counts the exercises with a new best (not each kind of best); "First time with N exercises" shows when there is no new best and some exercises have no earlier sets.
- "N of M exercises" is the exercises done of those the person did or skipped; ", N skipped" follows when there are skips.
- Earlier sets for the bests are all sets of other workouts that started before this one, so the same view works for an old workout later.
- "N people" is the change text of the sets `Stat`, shown without an arrow.
