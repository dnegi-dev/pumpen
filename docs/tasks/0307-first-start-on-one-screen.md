# 0307 – First start on one screen

| Field | Value |
| --- | --- |
| Issue | #307 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0039](0039-screen-first-start-wizard.md), [0208](0208-single-gym-setting.md), [0241](0241-fix-panic-after-finish-in-first-start.md) |

## Goal

From the link to the first exercise in under a minute. Everything that is not needed to log a set is asked later or not at all.

## Context

The first start has five steps (welcome, person, another person, same gym, gym name). The first-time persona needed 16 actions to reach an empty workout, and "Set up everyone who trains on this phone and your gym" sounded like office work. Apple's guideline asks for onboarding that is "fast, fun, and optional". Needs #306.

## Design

- One screen: "Welcome to pumpen", one sentence ("Log your sets with one tap. Everything stays on this phone."), one field "Your name", the main button **"Start training"**, a plain button "Look around first", and "Privacy notice".
- An empty name is allowed: the person is then called "Me".
- Saved silently: the person with `next_free_color`, a gym "My gym", which is also `single_gym` and `last_gym`.
- "Start training" starts a workout without a plan and opens the exercise list (#305, or the add options of today if that is not merged). "Look around first" opens Today.
- More people, the photo and color, gyms and their address are found under More, as today. The code of the old steps is removed where the People and Gyms screens cover it; the address search must still be reachable in the gym screen.
- The single place that renames "My gym" is the gym screen. With `single_gym` set, More shows "Gym" with that name instead of "Gyms".
- Keep the rule from 0241: after `replace(...)` no signal of the old screen is written.

## Acceptance criteria

1. **Given** a new phone, **when** a name is typed and "Start training" is tapped, **then** the exercise list is open; that is at most 3 actions after opening the app. Check: browser
2. **Given** an empty name, **then** it works too and the person is "Me". Check: browser
3. **Given** the finished start, **then** Today works, the gym is "My gym", and it can be renamed under More. Check: browser
4. **Given** a second person added under More, **then** both can be picked on Today. Check: browser
5. **Given** a phone that is already set up, **then** nothing changes. Check: browser
6. No panic or console error in any of these paths. Check: browser

## Out of scope

- A tour or tooltips.
- Restoring a backup from the first screen; an idea for later.

## Deviations

- The exercise list of #305 was not merged: "Start training" opens the empty workout of today,
  where "Add exercise" leads to the add options. Criterion 1 is met in full only with #305.
- On a phone that already has a gym (data without a person), no "My gym" is made; a single gym
  becomes the single one, with several the setting stays.
- The first start has no tap bar, in any style: its buttons are on the page and there is nothing
  to go back to.
- The gym screen had no address search. It is now in its "Location" dialog, with the hint and the
  link to the privacy notice.
- "The single place that renames" the gym: the name field under Settings > Gym is removed.
