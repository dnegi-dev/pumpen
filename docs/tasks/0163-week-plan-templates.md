# 0163 – Week plan templates: upper/lower, push/pull/legs, full body

| Field | Value |
| --- | --- |
| Issue | #163 |
| Related | [0162](0162-workout-types.md), [0145](0145-plans-list-screen.md), [0140](0140-navigation-redesign.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner picks a week plan template and gets one empty plan per training day, each with its workout type, so building a week is a few taps instead of building every plan from scratch.

## Context

There is no week concept today: plans are standalone ([0145](0145-plans-list-screen.md)). Workout types come from [0162](0162-workout-types.md). Templates are static data in `pumpen-core` (no store), each with a name, a short description and an ordered list of days; a day has a label and a built-in type. 💭 Assumption for the set: Full body 3 days (A, B, C); Upper/Lower 4 days (Upper A, Lower A, Upper B, Lower B); Push/Pull/Legs 3 days; Push/Pull/Legs twice 6 days. Choosing a template only creates the plans (named for example "Upper A", type set, no steps); the owner then fills each plan with the wizard. The result is the same plans the wizard makes, so nothing else about plans changes. The menu pattern of [0140](0140-navigation-redesign.md) applies.

## Acceptance criteria

1. **Given** the template list, **when** read, **then** it holds the four templates with days, labels and types, and every day type is a built-in type. Check: test
2. **Given** a template, **when** it is applied, **then** one plan per day is created with that day's label as name, its type, no steps. Check: test
3. **Given** a plan already has a name that a day would use, **when** the template is applied, **then** the new plan gets a numbered name instead (for example "Upper A 2"), and no existing plan changes. Check: test
4. **Given** the plans list, **when** it opens, **then** a row "Week plan templates" leads to a list of templates, each with days and a summary such as "4 days, Upper and Lower". Check: phone
5. **Given** a template, **when** it is tapped, **then** a preview page lists its days with their types and the bar's Next reads "Create plans". Check: phone
6. **Given** Next "Create plans", **when** tapped, **then** a `Dialog` names how many plans will be created; after confirming, the plans exist, the list opens and a "Saved" toast shows. Check: phone
7. **Given** the new screens, **when** compared with Machine and Settings, **then** they use the same components, bar and toast pattern. Check: phone

## Out of scope

- Assigning days to weekdays or reminders.
- Filling the plans with exercises automatically.
- Own templates saved by the owner.
- Changing the workout start flow.

## Deviations

- The summary of a template ("4 days, Upper and Lower") is the footer under its row, with one group per template. As the row value it was cut off at 390 px width.
- The row "Week plan templates" is the first group of the plans list, so it is visible without scrolling. Its summary is the number of templates.
- Plans from a template have no steps, so they do not pass the plan rules (at least one step). They are saved directly, not through `plan::create`. The wizard asks for an exercise before it saves such a plan again. Starting a workout with an empty plan gives a workout without steps, as with "No plan".
- After "Create plans" the app goes back two screens at once (`nav::back_by`) to the Plans list, which reloads and shows the new plans and the "Saved" toast.
- The template names are "Full body", "Upper / Lower", "Push / Pull / Legs" and "Push / Pull / Legs, twice"; the labels of the six-day template are Push A, Pull A, Legs A, Push B, Pull B, Legs B.
