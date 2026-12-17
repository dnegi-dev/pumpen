# 0199 – Workout: last time, status line, timers and free weights

| Field | Value |
| --- | --- |
| Issue | #199 |
| Related | [0193 design](0193-workout-flow-and-results-design.md#the-running-workout-phase-by-phase), [0197](0197-core-last-time-rest-and-finish.md), [0198](0198-ui-line-chart-and-stat.md), [0191](0191-workout-without-background-color.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) |

## Goal

At the machine the owner sees what he did last time, starts with those values without touching anything, and always knows what is happening: a set running for 0:42, rest for 1:24 and whether it is time to go, or which exercise is next. Dumbbell and barbell steps log without a machine.

## Context

`pumpen-web/src/screens/workout.rs` loads only this workout's sets, so `Ctx::prefill` falls back to target reps and the lightest weight on the first set of every exercise. No timer is shown; a duration set shows its time only in a `Banner` after it stopped. A step without a machine says "This exercise needs a machine first." (`Ctx::start`, `Ctx::content`). [0197](0197-core-last-time-rest-and-finish.md) adds `last_time`, `prefill`, `elapsed_ms`, `rest_ms`, `RestReminder` and `rest_ready`; [0198](0198-ui-line-chart-and-stat.md) adds `CarouselItem.caption`. [0191](0191-workout-without-background-color.md) removes the `Tint` from this screen first. Only edit `screens/workout.rs` and `screens/settings.rs`.

## Design

- **Load:** besides this workout's sets, keep the live stopped sets of earlier workouts for the exercises of the workout's steps (`Data.earlier_sets`), from the same `list()` call. Steps added later look up the same list.
- **Prefill:** `Ctx::prefill` calls `logging::prefill` with the running set, the sets done now on this step, `last_time` and the first value of the load list.
- **"Last time" caption** under the heading: "Last time: 60 kg × 10, 10, 8 · 12 Dec" (level: "Level 8 × 12"; duration: "1:30, 1:15"); "First time" when empty. Date as weekday and day when within 7 days, else day and month.
- **Status line** under the carousel, `--pu-text-large`, one of: "Hold ↑ to start", "Set 2 running · 0:42", "Rest 1:24", "Rest 1:31 · Ready", "3 of 3 done · Hold → for Leg press", "Up next: Leg press". A one-second interval updates a `now` signal while the document is visible (stopped on `visibilitychange` to hidden, re-read on visible), and every time comes from timestamps.
- **Duration sets:** the running time is the status line; the `Banner` "Time: …" after stopping is replaced by the logged-set row.
- **Rest reminder:** `rest_ready` with the phone's `AppSettings.rest_reminder`. On the change to ready, call `navigator.vibrate(200)` where it exists (Android), nothing else. "Ready" is a word, the accent color only adds to it.
- **Logged sets of this step** as a `MenuGroup` of `MenuRow`s ("1", value "60 kg × 10"), with no action yet (0200 makes them tappable).
- **Carousel captions:** each active participant's item shows "0:42" (running), "Rest 1:24", or "Done" (no step left); people not in the workout show none.
- **Free weights:** a step without a machine whose exercise kind is not `Machine` logs with `machine: None`; the load field steps through `weights::default_weights(None, None, Some(kind))`; the caption says "Free weight". Kind `Machine` keeps "Add a machine".
- **Do another first:** a plain button under the step when the person has more than one open step; it opens a `Dialog` listing the open steps by name; choosing one sets the person's `cursor`. It saves nothing.
- **Settings:** a row "Rest reminder" in the App group of the Settings hub with the value "90 s" opens a `Dialog` with a `Choice` (Off, 60 s, 90 s, 2 min, 3 min); the choice is saved at once.

## Acceptance criteria

1. **Given** a person who did leg press last week with 60 kg × 10, 10, 8, **when** they reach leg press, **then** the caption says "Last time: 60 kg × 10, 10, 8 · …" and reps 10 and 60 kg are pre-filled. Check: phone
2. **Given** two sets done now, **when** the third starts, **then** 8 reps and 60 kg are pre-filled (last time's third set). Check: phone
3. **Given** a running set, **when** the phone is locked for 2 minutes and unlocked, **then** the status line shows the correct running time at once. Check: phone
4. **Given** a stopped set and the reminder at 90 s, **when** 90 s pass, **then** the line reads "Rest 1:30 · Ready", and Android vibrates once. Check: phone
5. **Given** the reminder Off, **when** a person rests, **then** the line shows only "Rest m:ss". Check: phone
6. **Given** three people, **when** one runs a set and another rests, **then** their carousel items show "0:42" and "Rest 1:24". Check: phone
7. **Given** a dumbbell step without a machine, **when** Up is held, **then** a set starts and the load steps by 2 kg. Check: phone
8. **Given** two open steps, **when** "Do another first" picks the second, **then** that step is shown for this person only; the others are unchanged. Check: phone
9. **Given** the magic button, **when** used, **then** its four held moves behave as before (ADR 0009). Check: phone

## Out of scope

- Fixing or removing a set, finishing with running sets, the stale workout ([0200](0200-workout-fix-a-set-and-finish.md)).
- Notifications or sounds.

## Deviations

- `Data.earlier_sets` keeps the live stopped sets of all earlier workouts, not only those of the steps' exercises, so a replaced or added step also finds its last time. It is held in an `Arc`, so cloning the screen's data stays cheap.
- Last time with several loads joins sets of the same load (`60 kg × 10, 10, 8`) and separates different loads by a semicolon. A date within 7 days reads `Fri 12`.
- The status line shows "Up next: Leg press" while a person rests with no set yet on the step they are on, and "3 of 3 done · Hold → for Curl" instead of the rest time once the target sets are done (without a next step: "N of M done").
- "Next" on a step chosen with "Do another first" and not logged only returns to the first open step; it does not skip.
- The rest reminder is read when the workout screen opens; a change in Settings applies to the next open.
