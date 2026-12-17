# 0200 – Workout: fix a set, finish with running sets, stale workout

| Field | Value |
| --- | --- |
| Issue | #200 |
| Related | [0193 design](0193-workout-flow-and-results-design.md#undo-and-fixing-a-set), [0197](0197-core-last-time-rest-and-finish.md), [0199](0199-workout-last-time-and-timers.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

A set logged with the wrong weight is fixed or removed in two taps, a workout can be finished while someone still has a set running, and a workout left open overnight is closed at the time training really stopped.

## Context

After [0199](0199-workout-last-time-and-timers.md) the workout shows the logged sets of the step as rows without an action. `Ctx::ask_finish` refuses while a set runs ("Stop the running sets before you finish."); `Ctx::finish` calls `Workout::end` and goes to Home. On launch a running workout reopens whatever its age (`state.rs`, `start_screen`). [0197](0197-core-last-time-rest-and-finish.md) adds `edit_stopped`, `remove_set`, `finish_running`, `last_activity` and `end_at`. Only edit `pumpen-web/src/screens/workout.rs` and `docs/adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md`.

The owner accepted proposal P1 of the design on 2026-12-17: fixing a set with a tap and a `Dialog` amends ADR 0009, and this task writes that amendment.

## Design

- **Fix a set:** each logged-set row opens a `Dialog` "Set 2 · Leg press" with the reps and load `ValueField`s pre-filled from the set and the actions Save, Remove set (danger) and Cancel. Save calls `edit_stopped` and saves; Remove calls `remove_set` and saves; the step reopens if it has no live set left. A `Toast` confirms "Set 2 changed" or "Set 2 removed". Duration sets show only Remove.
- **Toast after a set:** after Down, a `Toast` "Set 2 logged" (no action).
- **Finish preview:** the confirm view shows "52 min · 3 people · 41 sets", a line per participant "Anna: 5 of 6 exercises", and for each running set "Ben's running set will be logged with 12 reps." or "… will be removed (no reps)". The refusal is gone.
- **Finish:** `finish_running` at now, save its sets, then `end_at(now)` and save the workout. Navigation after finishing stays Home until [0201](0201-workout-summary-screen.md).
- **Stale workout:** when the screen loads a running workout whose `last_activity` is more than 3 hours before now, a `Dialog` "This workout is still open." with the text "Last activity at 19:15 yesterday." and the actions "Finish at 19:15" (finish as above at `last_activity`) and "Keep going".
- **ADR 0009 amendment** (a section "Amendment: fixing a logged set"): in the workout, a logged set is edited or removed by tapping its row and confirming in a `Dialog`, as ADR 0012 does outside the workout; the magic button's moves are unchanged; the Enforcement review item names this exception.

## Acceptance criteria

1. **Given** a logged set of 60 kg × 10, **when** its row is tapped and the weight changed to 62.5 kg and saved, **then** the row shows 62.5 kg × 10 and the next prefill uses it. Check: phone
2. **Given** the only set of a step, **when** it is removed in the `Dialog`, **then** the step is open again for that person and no other person is affected. Check: phone
3. **Given** Cancel in the `Dialog`, **when** tapped, **then** nothing changes. Check: phone
4. **Given** a running set with reps and one on a reps exercise without reps, **when** the workout is finished, **then** the preview names both, the first is logged at the finish time and the second removed. Check: phone
5. **Given** a running workout with its last set 5 hours ago, **when** the app opens, **then** the stale `Dialog` shows; "Finish at …" ends the workout at that time; "Keep going" leaves it running. Check: phone
6. **Given** a running workout with its last set 20 minutes ago, **when** the app opens, **then** no `Dialog` shows. Check: phone
7. **Given** ADR 0009, **when** this task is done, **then** it has the amendment section and its Enforcement names the exception. Check: docs

## Out of scope

- The summary screen ([0201](0201-workout-summary-screen.md)).
- Editing a set's times.
- Logging a set with Down alone (proposal P2).

## Deviations

- The row dialog keeps the rows without a chevron, like the other dialogs of the screen.
- The finish preview counts a running set that will be logged among the sets and the exercises of its person; one that will be removed is not counted.
- "Set 2 logged" counts the logged sets of the step after the new one (the set's number on the step), not the workout.
- After a fix or a removal the reps and load of the next set are computed again (core `prefill`); a set of last time with the same number still wins over the set just fixed.
