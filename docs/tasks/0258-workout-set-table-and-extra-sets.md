# 0258 – Workout: set table with last time per set, extra sets, back to a done exercise

| Field | Value |
| --- | --- |
| Issue | #258 |
| Related | [0253 design](0253-workout-experience-design.md#1-every-set-one-by-one), [0200](0200-workout-fix-a-set-and-finish.md), [0234](0234-ui-calendar-grid-table-and-step-nav.md) |

## Goal

Each set of an exercise is a row: last time's value next to today's, the next set marked, extra sets allowed and labelled. A reload keeps the owner on the exercise he was doing, and he can go back to an exercise he already did to add a set.

## Context

`screens/workout.rs` lists today's stopped sets in a "Logged" `MenuGroup` whose rows open the fix-a-set `Dialog`, shows a "Last time: …" caption, and offers "Do another first" with the open steps only. `displayed_step` uses the running set, then the in-memory `cursor`, then `current_step`. After #257 the header caption and the ring exist.

- **Dependencies:** #257 (chain W, same file), #254 (`resume_step`, `set_rows`, `prefill`), #234 (`Table`).
- **Files:** `pumpen-web/src/screens/workout.rs` only.

## Design

- **Set table** in place of the "Logged" group, from `set_rows` with last time and today's sets of the person and step: a `Table` with columns Set, Last time (numeric) and Today (numeric). Cells: Set "3" or "4 · extra"; Last time `set_text` or "—"; Today `set_text` + " ✓", "running 0:42", "next" or "—". `on_row` opens the fix-a-set `Dialog` for a Done row; other rows do nothing. The table shows as soon as the step can log (also before the first set).
- **"Last time: …" caption** shows only when the table has no last-time value at all ("First time"), so it is not said twice.
- **Resume:** `displayed_step` calls `resume_step` after the running set and the cursor and before `current_step`.
- **Extra set wording:** the progress parts of the screen say "Set 4 · extra" instead of "set 4 of 3".
- **Go to exercise:** the "Do another first" button and `Dialog` are renamed "Go to exercise". The `Dialog` lists open steps (as today) and then a `MenuGroup` "Done" with the steps that have a live stopped set of the person, each with value "3 of 3" (stopped sets of target sets). Choosing a done step sets the cursor to it, as for an open step. The button shows while no set runs and the person has another open or done step.
- **Prefill:** the screen passes what `prefill` needs; with #254's rule a deliberately changed load carries to the next set.

## Acceptance criteria

1. **Given** target 3 × 10 and last time 60 kg × 10, 10, 8, **when** the exercise opens, **then** the table shows 3 rows with last time's values and "next", "—", "—". Check: phone
2. **Given** two sets done, **when** row 1 is tapped, **then** the fix-a-set `Dialog` opens for set 1; **when** row 3 is tapped, **then** nothing opens. Check: phone
3. **Given** 3 of 3 done, **when** another set is started and stopped, **then** row "4 · extra" appears with its value. Check: phone
4. **Given** 1 of 3 sets done, **when** the app is reloaded, **then** the same exercise shows with set 2 next. Check: phone
5. **Given** step 1 done and step 2 shown, **when** Go to exercise is opened and step 1 is chosen, **then** step 1 shows its table and Start adds set 4 as extra; **when** Next exercise is used, **then** the first open step shows. Check: phone
6. **Given** set 1 done at 62.5 kg where last time was 60 kg, **when** set 2 is prefilled, **then** the weight is 62.5 kg. Check: phone
7. **Given** 200 %, **when** the table shows, **then** it reflows with the column titles and nothing scrolls sideways. Check: phone
8. **Given** the workspace, **when** fmt, clippy, tests and the trunk build run, **then** they pass. Check: test

## Out of scope

- Suggestions and the good-set word (#259).
- Changing the plan's target sets.

## Deviations

- **Next exercise sets the cursor instead of clearing it.** With `resume_step` in `displayed_step`, clearing the cursor after Next exercise (or after a skip) would bring the person back to an exercise left before its target. `go_to_open` puts the cursor on the first open step instead.
- The date of last time moved from the removed "Last time: …" caption to the caption of the table ("Last time: Fri 18"); the line under the name says "First time" only when there is no last time.
- Wording beyond the spec: the ring caption and the status line say "set 4 · extra" while an extra set runs, and "4 sets done" (not "4 of 3 done") once the target is passed.
- The "Go to exercise" list keeps the open steps in an unnamed group above the group "Done".
- Two existing tests (`a_person_stays_on_the_step_they_logged_until_they_move_on`, `a_late_joiner_starts_where_the_others_are`) now use a target of 1 set, because with `resume_step` an exercise below its target is shown again; a new test covers the reload case.
