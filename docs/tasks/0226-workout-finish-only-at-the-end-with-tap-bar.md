# 0226 – Workout: with the tap bar, Finish workout appears only at the end

| Field | Value |
| --- | --- |
| Issue | #226 |
| Related | [0206](0206-workout-follows-navigation-setting.md), [0200](0200-workout-fix-a-set-and-finish.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

With the navigation style "bar" (no magic button), the workout does not offer "Finish workout" while exercises are still open. It shows up when the last exercise is done, so it is not tapped by mistake in the middle of a workout.

## Context

After [0206](0206-workout-follows-navigation-setting.md) the bar of the workout has Back, Start or Stop set, and Next exercise. In `screens/workout.rs` a plain "Finish workout" button sits at the bottom of the page all the time and asks the finish question (`ask_finish`, `confirm_end`, [0200](0200-workout-fix-a-set-and-finish.md)). With the magic button the finish stays a move of its own and is not affected by this task.

## Design

- **Only the style "bar".** Held and instant keep today's behaviour.
- **The end:** the workout is at its end when no active person has an open exercise left (`current_step` is none for each of them), the state in which Next says "That was the last exercise".
- **Before the end:** the plain "Finish workout" button on the page is not shown, and the bar keeps Back, Start or Stop set, Next exercise.
- **At the end:** the right slot of the bar shows "Finish workout" instead of "Next exercise" and asks the finish question as today. The page button is shown too. "Add a machine" stays on the page.
- **Ending early:** the "Other options" dialog of the current step gets one row "Finish workout now", shown in this style only before the end, and asking the same question. It is the only way to end early, and it takes two taps, so it is not hit by accident. It follows [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md): the finish question is a `Dialog`.
- No new component; the bar already takes a third slot.

## Acceptance criteria

1. **Given** style "bar" and open exercises, **when** the workout is open, **then** no "Finish workout" button shows on the page and the right bar slot says "Next exercise". Check: phone
2. **Given** style "bar" and the last exercise logged, **when** the workout is open, **then** the right bar slot says "Finish workout" and asks the finish question. Check: phone
3. **Given** style "bar" and open exercises, **when** "Other options" is opened, **then** "Finish workout now" is there and asks the finish question. Check: phone
4. **Given** the style "held" or "instant", **when** the workout is open, **then** nothing changes. Check: phone
5. **Given** two people with one still open, **when** one is done, **then** the end is not reached until both are. Check: test (the end rule) and phone

## Out of scope

- Changing the finish question, the summary or the stale-workout dialog.
- Hiding the finish move of the magic button styles.

## Deviations

The step screen had an "Other options" button only on a replaced step. In the style "bar" it now shows on every step before the end, otherwise "Finish workout now" would be unreachable. The finish question text still says "Hold the magic button to the right to finish." (unchanged, out of scope).
