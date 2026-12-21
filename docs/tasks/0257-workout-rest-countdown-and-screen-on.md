# 0257 – Workout: rest countdown ring, ±15 s, screen kept on, rest sound

| Field | Value |
| --- | --- |
| Issue | #257 |
| Related | [0253 design](0253-workout-experience-design.md#5-rest-how-long-it-still-lasts), [0199](0199-workout-last-time-and-timers.md), [0206](0206-workout-follows-navigation-setting.md), [0226](0226-workout-finish-only-at-the-end-with-tap-bar.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

During a rest the owner sees at a glance how long it still lasts, can stretch or shorten this rest by 15 s, the phone stays awake so the reminder is not missed, and a short beep can mark the end. The top of the screen shows time and progress as pictures with words.

## Context

`screens/workout.rs` shows a status line ("Rest 1:24 · Ready") under the carousel, carousel captions ("Rest 1:24"), and vibrates once on Android when a rest reaches the reminder (`ready_people`, `vibrate`). The screen clock ticks every second and re-reads on `visibilitychange`. Below the status line: heading, then captions for last time, "Instead of …", "Exercise 2 of 5, set 1 of 3" and the machine. Settings → App has a "Rest reminder" row (`settings.rs`). The status words say "Hold" in every navigation style.

- **Dependencies:** #254 (`rest_left`, `RestSound`, `WorkoutScreen`), #256 (`ProgressRing`, `SegmentBar`), #226 (PR #246, also `workout.rs`).
- **Files:** `pumpen-web/src/screens/workout.rs`, `pumpen-web/src/screens/settings.rs`. No other file; no new crate and no new `web-sys` feature (Wake Lock and Web Audio are reached with `js_sys::Reflect`, as `vibrate` does).

## Design

- **Ring** under the carousel, for the person in the middle:
  - Rest with a reminder: `fraction` = left / target, `value` = remaining `m:ss`, `caption` "left of 1:30"; over: `done`, value "Ready", caption "+0:12 over". Label "Rest, 1 minute 6 seconds left of 1 minute 30".
  - Running set: `fraction` `None`, value elapsed, caption "set 3"; for a Duration exercise with last time's set of the same number, `fraction` = elapsed / last time's time (capped at 1), caption "of 1:30", and past it "longer than last time".
  - No ring before the first set of the person in this workout, with the reminder Off during a rest (the status line counts up as today), or while finishing.
- **−15 s / +15 s** buttons (plain `Button`s in a `Row`) under the ring during a rest with a reminder. They change an in-memory `adjust` per person (`BTreeMap<RecordId, i64>`), cleared when the person starts a set. `rest_left` applies the limits.
- **Status line** keeps its role below the ring with words by navigation style: held "Hold ↑ to start" / "Hold → for Leg press"; instant "Swipe ↑ to start" / "Swipe → for Leg press"; bar "Tap Start set" / "Next exercise: Leg press". During a rest it says "Set 2 of 3 done · next: set 3"; once the target is reached, "3 of 3 done · Start set adds one more" in the style's words.
- **Header:** one caption "Machine 4 · Exercise 2 of 5 · 38 min" (machine or "Free weight", place in the workout, whole minutes since `started_at`) replaces the progress and machine captions; "Instead of …" stays. Under it a `SegmentBar` of the steps the person sees (`seen_by`): Done (a live stopped set), Skipped (a skip and no set), Current (the shown step), Open. Label "Exercise 2 of 5, 1 done".
- **Carousel captions:** "1:06 left" and "Ready" when the reminder is on; as today when it is off.
- **Sound:** when `rest_sound` is `Beep`, the existing ready effect also plays two beeps (880 Hz, 150 ms each, 100 ms apart) through an `AudioContext` created and resumed in the first `start` or `stop` of the screen; only while the document is visible.
- **Screen on:** when `screen` is `KeepOn` and `navigator.wakeLock` exists, request a `"screen"` lock when the workout is loaded and running, request again on `visibilitychange` to visible, release it on cleanup and after finishing. Errors are ignored.
- **Settings → App:** rows "Rest sound" (Off / Beep, caption "Plays only while the screen is on; the phone's silent mode may mute it") and "Screen during a workout" (Keep on / Normal, caption "Keeps the screen on if the phone allows it"), each a `Dialog` with a `Choice` like "Rest reminder".

## Acceptance criteria

1. **Given** reminder 90 s and a set stopped 24 s ago, **when** the workout shows, **then** the ring is about three quarters full with "1:06" and "left of 1:30". Check: phone
2. **Given** that rest, **when** +15 s is tapped, **then** it shows "1:21" and "left of 1:45"; **when** the next set starts, **then** the next rest uses 90 s again. Check: phone
3. **Given** the rest passes the target, **when** the screen shows, **then** "✓ Ready" and "+0:05 over", the carousel caption "Ready", one vibration on Android, and two beeps if Rest sound is Beep. Check: phone
4. **Given** reminder Off, **when** resting, **then** no ring and no ±15 s; the status line counts up. Check: phone
5. **Given** a plank set with last time's set 1 at 1:30, **when** set 1 runs for 45 s, **then** the ring is half full with "of 1:30". Check: phone
6. **Given** Screen during a workout = Keep on on an iPhone with iOS 18.4 or later as a Home Screen app, **when** resting 3 minutes without touching the phone, **then** the screen stays on; **given** Normal, **then** it locks as set in the phone. Check: phone
7. **Given** the tap bar, **when** before a set, **then** the status line says "Tap Start set" and no text says "Hold". Check: test (the text function) and phone
8. **Given** a workout of 5 steps with step 1 done and step 2 shown, **when** the header shows, **then** the caption reads "… · Exercise 2 of 5 · N min" and the segment bar shows Done, Current, Open, Open, Open. Check: phone
9. **Given** dark mode and 200 %, **when** resting, **then** ring, buttons and header fit 390 px and stay readable. Check: phone
10. **Given** the workspace, **when** fmt, clippy, tests and the trunk build run, **then** they pass. Check: test

## Out of scope

- The set table, "Go to exercise" and suggestions (#258, #259).
- Notifications, rest per exercise, pausing a rest.

## Deviations

- While a set runs the status line says "Set 3 running" without the clock, because the ring shows the time. The old "Rest 1:24 · Ready" wording is gone when the reminder is on; the ring and the carousel caption carry it.
- With the reminder on, a rest before the first set of a step keeps "Up next: Leg press" (as before), and "Set 2 of 3 done · next: set 3" shows from the second set on.
- "Exercise 2 of 5" and the bar count the steps the person sees (`seen_by`), not all steps of the workout.
- The reminder moment (vibration, beep) follows the rest target after the ±15 s change.
- The finish question ("Hold the magic button to the right to finish.") now fits the navigation style: "Swipe …" for the instant button, "Tap Finish workout to finish." for the bar (asked by the owner, not in the spec).
- The text of the Rest reminder dialog now says that the ring counts the rest down.
- The beep has a gain of 0.2 so it does not click or startle.
