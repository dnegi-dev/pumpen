# 0308 – Finish: celebrate, do it again, save as plan

| Field | Value |
| --- | --- |
| Issue | #308 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0201](0201-workout-summary-screen.md), [0235](0235-summary-muscles-week-and-set-table.md), [0252](0252-summary-new-bests-named.md) |

## Goal

The end of a workout is the moment that makes the owner come back. It shows what was achieved, first and in plain words, and keeps it for next time.

## Context

The summary has the right data but starts with "0 min" and prints "↓ 75 % vs 17 Dec" in large type directly below two new bests. "2 skipped" reads like a failure. There is no way to repeat a workout: the spontaneous persona gave up looking. Needs #300, #302 and #304.

## Design

From top to bottom:

1. **`GoalRing`** with the week ("2 of 2 workouts this week") and one headline: "Weekly goal reached!", else "New best!", else "Nice work, Dani!". Without a goal, the check mark alone.
2. **Three numbers:** sets, kg moved (time for cardio only), new bests (minutes when there are none).
3. **New bests** in the reward color, in words: "Lat pulldown 55 kg, 5 kg more".
4. **What you did:** "All 4 exercises done" when a plan was completed (nothing when not), then each exercise in one line, "Leg press · 3 sets · 80 kg × 10". A tap opens its sets, as today.
5. **`WeekStrip`**, then a `Disclosure` "More details" with muscles, volume and the comparison with last time, both directions, as today.

- **Two or more people:** the person tabs are at the top, and the headline, ring and numbers belong to the person shown. Nothing is added up over people.
- **"Skipped" is not mentioned** on the summary. Workout details in the history keep it. The count of exercises is the same in the finish question and here (persona finding: "1 of 4" there, "1 of 1" here).
- **Actions:** "Done" is the main button and opens Today. "Save as plan" (tonal) is there for a workout without a plan: one field with a proposed name (the two muscles trained most, "Chest and back"), then a toast "Saved under Plans". In the history detail the same button is there, and "Do it again" starts a new workout from it.
- **A workout without a logged set** is not saved (0304) and has no summary.
- The headline and the ring come in once within 0.5 s. With reduced motion nothing moves. No confetti, no sound.

## Acceptance criteria

1. **Given** a finished workout with a new best, **then** the first screen without scrolling shows the headline, the three numbers and the best, and no "↓". Check: browser at 390 × 844
2. **Given** less volume than last time, **then** this is only in "More details". Check: browser
3. **Given** the workout that reaches the weekly goal, **then** the headline says so; the next one that week says "Nice work" or "New best!". Check: test of the headline rule
4. **Given** two people, **then** each one sees only their own numbers. Check: browser
5. **Given** a free workout, **when** it is saved as a plan, **then** the plan is in Plans with the exercises done and Today can propose it. Check: browser
6. **Given** a workout in the history, **when** "Do it again" is tapped, **then** a new workout with the same exercises runs. While another one runs, the button is replaced by "Continue workout". Check: browser
7. **Given** a set that is fixed on the summary, **then** headline, numbers and bests are updated. Check: browser

## Out of scope

- Sharing the result as a picture.

## Deviations

- The line under the headline says "1 of 2 training days this week", not "workouts": the goal
  counts trained days, as on Today (#300). It can say "3 of 2" after the goal.
- The exercise rows open the list of sets on the summary after a workout too, not only in the
  history, so that criterion 7 works there.
- "All 4 exercises done" counts the exercises as the finish question does.
- The calendar row of the week became the `WeekStrip`; "Workout 2 this week · 1 h 40 min" moved
  to "More details", next to the date, gym and duration.
- Without weights the second number is the time, and the third is left out when there are no new
  bests, so that no number shows twice.
- The history detail still names skipped exercises ("2 skipped" under "What you did").
- "Save as plan" does not link the workout to the new plan. A later visit of that workout offers
  the button again. The plan is made from the sets of the person shown.
- New in `pumpen-ui`: `Celebrate`, `StatRow` and `RowTone::Reward`.
- Reduced motion was not checked in a browser; the animation is inside the
  `no-preference` media query.
