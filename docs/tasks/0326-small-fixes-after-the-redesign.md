# 0326 – Small fixes after the everyday-use redesign

| Field | Value |
| --- | --- |
| Issue | #326 |
| Related | [0299 design](0299-everyday-use-design.md), [0304](0304-workout-one-tap-screen.md), [0308](0308-finish-celebrate-and-repeat.md), [0309](0309-plans-in-one-place.md) |

## Goal

The rough edges found while #300 to #310 were built and checked are gone.

## Context

Each point comes from the "Deviations" of those specs or from the final run through the app on 2026-12-23. They are small and touch the same screens, so they are one task. It starts after #325, which clears up the same files.

## Design

1. **A saved workout knows its plan.** "Save as plan" stores the new plan's id in `Workout::plan` in the same step. The button is then gone, also later in the history. Today counts the plan as trained, so it does not propose it again right away when there is another plan. If the plan is deleted later, the button is back. A workout gives one plan, also with two people: it is made from the person shown.
2. **Minutes in a saved plan.** `plan_from_workout` sets `target_seconds` for a time-only exercise: the length of its last set, rounded to minutes, at least 1. The plan then reads "10 min" and not "1 set". Weights stay out, because the last value is proposed anyway.
3. **Undo after "Stop set".** With Settings on "Start and stop", the toast of a stopped set has "Undo" as with one tap. Undo removes the set; the workout is then as it was before "Start set".
4. **A plan draft survives a reload.** The draft of the editor is kept in `localStorage` until it is saved or discarded. After a reload, Plans shows "Unsaved plan: Push day" with "Continue" and "Discard".
5. **A second person in an empty workout.** "Who trains" is also in the sheet while the workout has no exercise yet.
6. **Short workouts.** A workout under a minute says "< 1 min", never "0 min" or "0 minutes".
7. **New machine form:** an error is shown once, next to "Create machine", not twice.
8. **At 200 %** the headings "Exercises" and "Machines" stay inside their box, and a long plan name wraps on the plan page.
9. **Weekly goal passed:** "3 training days this week, goal 2" instead of "3 of 2 training days".
10. **No open sets without a plan.** Finishing a workout names open sets only for exercises that came from a plan. In a free workout the number of sets is only a proposal.
11. **Take an exercise back in the plan editor:** in the sheet "Add exercise", a second tap on a checked exercise unchecks it, as long as it was added in this sheet.
12. **No guessed chest.** If the muscle of a new exercise cannot be told from its name, no muscle is selected and the sheet asks for it. Today it silently becomes Chest, even for "Hip thrust".
13. **The toast** at 200 % does not cover the exercise name or its line.

## Acceptance criteria

1. **Given** a free workout that was saved as a plan, **when** it is opened later in the history, **then** there is no "Save as plan". After the plan is deleted, there is. Check: browser
2. **Given** two plans, one just made from today's workout, **then** Today proposes the other one. Check: test and browser
3. **Given** a workout with 10 min 20 s on the bike, **when** it is saved as a plan, **then** the plan says "10 min" and the next workout offers "Log 10 min". Check: test and browser
4. **Given** "Start and stop", **when** a set is stopped and "Undo" is tapped, **then** the set is gone and "Start set" is offered. Check: browser
5. **Given** an unsaved plan with two exercises, **when** the page is reloaded, **then** Plans offers to continue it with everything in it; after "Discard" it is gone. Check: browser
6. **Given** a damaged draft in `localStorage`, **then** the app starts and the draft is dropped. Check: test
7. **Given** "Just train", **when** the second person is added before the first exercise, **then** both are in the workout. Check: browser
8. **Given** a workout of 20 seconds, **then** it says "< 1 min" on the summary and in Progress. Check: test and browser
9. **Given** the form without a name, **then** one error is shown. Check: browser
10. **Given** 200 %, **then** point 8 holds for both headings and a plan name of 40 characters. Check: browser
11. **Given** 3 training days with a goal of 2, and 1 with a goal of 2, **then** the texts are "3 training days this week, goal 2" and "1 of 2 training days this week". Check: test
12. **Given** a free workout with 1 of 3 proposed sets done, **when** it is finished, **then** no open sets are named; from a plan they are. Check: test and browser
13. **Given** an exercise checked by mistake in the plan editor, **when** it is tapped again, **then** it is not in the plan. Check: browser
14. **Given** a new exercise "Zercher", **then** a muscle has to be chosen before it is added. Check: test and browser
15. **Given** 200 % and a logged set, **then** the toast covers neither point 13's name nor line. Check: browser

## Out of scope

- Undo for finishing a workout.
- Linking workouts that were saved as a plan before this task.

## Deviations

- Point 7: with no name and no exercise the form still shows two messages, one at each field, as they are two errors. Fixed is the storage or code error, which showed at the top and above "Create machine".
- Point 3: after a reload between "Start set" and "Stop set", "Undo" removes the set but does not bring back a changed rest time.
- Point 4: since a draft now survives, opening the editor for another plan asks "Discard the unsaved plan?" first. "Discard" on the Plans tab asks too.
- Point 6: the workout header and the finish question also say "< 1 min".
- Point 9: the week card on Today and Progress says "3 this week, goal 2" as well.
- Point 10: in a workout from a plan, an exercise added during the workout is not counted as open. Once the plan is deleted, all count.
- Point 13: when the screen is narrower than 18rem the workout toast is shown at the top, where it covers "Today" for its few seconds. The exercise name in the workout is also a little smaller there, so it is not broken inside a word.
