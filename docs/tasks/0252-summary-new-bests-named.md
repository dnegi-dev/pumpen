# 0252 – Summary: name the new bests and how much they improved

| Field | Value |
| --- | --- |
| Issue | #252 |
| Related | [0247 design (A)](0247-past-workouts-and-results-design.md#a-the-summary-the-moment-of-a-best), [0201](0201-workout-summary-screen.md), [0235](0235-summary-muscles-week-and-set-table.md), [0248](0248-core-previous-best-and-rep-bests.md), [0193 personal bests](0193-workout-flow-and-results-design.md#personal-bests) |

## Goal

Right after a workout, and in the detail of an old one, each person sees which exercises they set a best on and by how much, without opening the "Exercises" list.

## Context

`WorkoutSummary` in `pumpen-web/src/screens/summary.rs` shows the headline "★ 2 new bests" and hides which ones in the closed "Exercises" `Disclosure` ("★ Best 80 kg × 8"). `person_views` already calls `stats::bests` per exercise and keeps the first best (the heaviest weight wins over the 1RM). [0235](0235-summary-muscles-week-and-set-table.md) adds muscles, the week strip and the set table to this file. [0248](0248-core-previous-best-and-rep-bests.md) adds `stats::{previous_best, best_value}`.

- **Dependencies:** 0235 (same file), 0248.
- **Files:** `pumpen-web/src/screens/summary.rs` only.

## Design

- **Data:** per person, per exercise with a best, keep the chosen `Best` (kind and set), the exercise id and name, and `step = best_value(kind, set) − previous_best(person, exercise, kind, earlier)` with the same `earlier` sets `bests` uses.
- **Block:** right after the headline and before the volume line, a `MenuGroup` without header, one `MenuRow` per best in the order of the exercise lines: title "★ " + exercise name; value the best and its step:
  - `HeaviestWeight`: "80 kg × 8 · ↑ 2.5 kg" (set as `set_text`, step in kg as `change_text` writes kg);
  - `BestE1rm`: "1RM 61 kg · ↑ 1 kg" (the est. 1RM of the set, rounded as on the exercise hub);
  - `HighestLevel`: "Level 9 × 12 · ↑ 1 level";
  - `LongestSet`: "4:10 · ↑ 0:20".
- **Length:** at most 5 rows (assumption); with more, a sixth row "and N more" opens the "Exercises" `Disclosure` (sets its `open` signal).
- **Tap:** a best row opens `Screen::Exercise(exercise)` (as "Open exercise" does today).
- **Hidden** when the person has no best; a first time keeps today's headline and adds no rows.
- **The exercise rows** inside "Exercises" stay as they are ("★ Best …").

## Acceptance criteria

1. **Given** Anna beat her heaviest leg press of 77.5 kg with 80 kg × 8, **when** the Summary shows, **then** a row reads "★ Leg press" with "80 kg × 8 · ↑ 2.5 kg". Check: phone
2. **Given** only a better est. 1RM on the chest press, **when** shown, **then** the row reads "1RM … · ↑ …" in kg. Check: phone
3. **Given** a level best and a duration best, **when** shown, **then** the rows say "Level 9 × 12 · ↑ 1 level" and "4:10 · ↑ 0:20". Check: phone
4. **Given** seven bests, **when** shown, **then** five rows and "and 2 more"; that row opens "Exercises". Check: phone
5. **Given** no best, or a first time with every exercise, **when** shown, **then** no best rows. Check: phone
6. **Given** two people, **when** the other is chosen, **then** the rows are theirs. Check: phone
7. **Given** a best row, **when** tapped, **then** the exercise hub opens. Check: phone
8. **Given** an old workout in History, **when** its detail shows, **then** the same rows show, computed against the sets before that workout. Check: phone
9. **Given** 200 % UI size and dark mode, **when** shown, **then** the value wraps under the title and nothing scrolls sideways. Check: phone
10. **Given** the step texts, **when** tested, **then** a helper gives "↑ 2.5 kg", "↑ 1 level" and "↑ 0:20" for the three units. Check: test

## Out of scope

- Celebrating a best during the workout (workout design).
- Animations, sounds or vibration.
- Changing the headline, volume line or the "Exercises" rows.

## Deviations

- A best row is one title "★ Leg press · 80 kg × 8 · ↑ 2.5 kg" and not a title with a `value`: `MenuRow`'s value is a single line that is cut with an ellipsis (about 55 % of the row), which hid the step at 390 px. The title wraps instead. A wrapping value in `MenuRow` would be a change in `pumpen-ui`, outside this task.
