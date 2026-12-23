# 0304 – Workout: one calm screen, one tap per set

| Field | Value |
| --- | --- |
| Issue | #304 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0206](0206-workout-follows-navigation-setting.md), [0226](0226-workout-finish-only-at-the-end-with-tap-bar.md), [0257](0257-workout-rest-countdown-and-screen-on.md), [0258](0258-workout-set-table-and-extra-sets.md) |

## Goal

Weight, reps, rest and the one next action are always visible, without scrolling, in reach of one thumb. A planned set is logged with one tap.

## Context

Today a set takes two taps (Start, Stop) and about three glances. While a set runs or a rest counts down, the ring and three headings push the weight below the screen edge. "Start set" and "Next exercise" have the same color and size, so a mistap can skip an exercise. Back leads to the Start screen, which looks as if the workout were gone. Needs #300, #302 and #303.

## Design

```text
‹ Today                Full body B · 18 min
(D) Dani 1:06   (K) Kim ready                if the phone has 2 or more people
[Ba] Lat pulldown
     Exercise 1 of 4
↑ 5 kg more: last time you hit every set.    before set 1 only
 ✓  55 kg × 10                 last 50 kg × 10 a tap on a row fixes the set
 2  Now                        last 50 × 10
 3  Later                      last 50 × 10
┌ dock ────────────────────────────────────┐
│ 1:06 ████████░░░░  −15 s  +15 s          │ rest only
│ [ −  10 reps  + ]  [ −  55 kg  + ]       │
│ [ Exercises ]  [      Log set 2        ] │
└──────────────────────────────────────────┘
```

- **One main button** that always says what comes next: "Log set 2", then "Next: Shoulder press" once the planned sets are done, then "Finish workout" when nobody has an open exercise. "One more set" is a row at the end of the set list in the last two cases, never in the dock: in the prototype test it took the place of the main button and a habit tap logged an extra set. There is no second button of the same weight, and the main button never moves.
- **One tap** (`set_logging` = `OneTap`): the button saves the set with the shown values, starts the rest and shows a toast "Set 2 logged" with **Undo** for 5 seconds. Undo removes the set and puts the values and the rest back. A second tap within 800 ms is ignored. This replaces the hold of ADR 0009 as the protection against stray touches.
- **Start and stop** stays as a choice in Settings, Workout: "Logging a set: One tap / Start and stop". Then the button reads "Start set 2" and "Stop set 2".
- **Time-only exercises:** the main button starts and stops a timer ("Start", "Stop · 4:32"). Before the start a minutes stepper and a plain button "Log 10 min" record it without the timer. A stop within 5 seconds of the start is discarded with the toast "Too short, not logged".
- **Exercises sheet** (side button): every exercise with "1 of 3 sets", a tap goes there; "Add exercise" (#305); "Who trains" with the people of the phone, where a tap adds or removes; and "Finish workout" as an outlined button in the footer of the sheet, which stays visible while the list scrolls. Finish early is therefore always two taps away in the same place, and not beside the main button, as the owner asked in #226. Swipe to remove (0287) works here.
- **Whose set it is** is always clear when the phone has more than one person: the faces row is shown even with one participant, with the name, and with two or more the button reads "Kim: log set 2". In the prototype test two sets landed with the wrong person because nothing said whose turn it was.
- **People:** tap a face to switch. A swipe on it still works in the magic button styles. A person who joins starts at the exercise that is on the screen.
- **Text size:** "reps", "kg", the last values and the rest are at least `--pu-text-caption` and use `--pu-fg` or a color with 4.5 : 1. An earlier value always has its unit.
- **Rest** is the `TimeBar` in the dock. Sound, vibration, wake lock and ±15 s stay as they are.
- **Suggestion** is one line. A tap on it opens the reason and "Use last time's".
- **Machine settings, replacement and "Other options"** move into a `Disclosure` "Machine and options" below the set list. It opens by itself when the exercise has setting fields without a value, or no replacement was chosen yet.
- **Back** ("‹ Today" and the system back) goes to Today, where the workout is shown as running. The workout keeps running.
- **Finish question:** one `Dialog` with "Finish workout" and "Keep going". No other finish button is on the screen then. It names what is open ("4 sets are still open") without blame. With no logged set it says "Nothing logged yet" and offers "Discard workout".
- **Magic button styles:** same screen; the dock shows rest and steppers without the button row, and the button does the actions. With one tap, Up is "Log set" and there is no Down. The exercises sheet opens from a plain button on the page.
- `workout.rs` has 4,800 lines. This task moves the view into `screens/workout/` (screen, dock, exercises sheet, options) without changing the rules in the functions it moves.

## Acceptance criteria

1. **Given** 390 × 844 at 100 % and one person, **when** a set is due, a rest runs or a set runs, **then** weight, reps, the rest time and the main button are visible without scrolling. Check: browser, all three states
2. **Given** `OneTap` and a planned set with unchanged values, **when** it is logged, **then** it takes one tap; one step more weight takes two. Check: browser
3. **Given** a logged set, **when** Undo is tapped within 5 seconds, **then** the set is gone after a reload and the values are as before. Check: browser
4. **Given** two taps within 800 ms, **then** one set is saved. Check: test of the rule and browser
5. **Given** the last planned set, **then** the button names the next open exercise, and "One more set" logs another. Check: browser
6. **Given** open exercises, **when** the exercises sheet is open, **then** "Finish workout" is there; it is not on the page or in the dock. Check: browser
7. **Given** two people, **when** a face is tapped, **then** that person's exercise, values and rest are shown. **When** a person joins from the sheet, **then** they start at the exercise on the screen. Check: browser
8. **Given** a running workout, **when** Back is used, **then** Today opens and says the workout runs; the way back leads to the same exercise. Check: browser
9. **Given** a treadmill, **when** "Log 10 min" is tapped, **then** a set of 10:00 is saved. Check: browser
10. **Given** `StartStop` or a magic button style, **then** sets can be started, stopped and finished as before. Check: browser
11. **Given** a reload in any state, **then** nothing is lost and the place is the same (0254). Check: browser
12. **Given** any change from set to rest to next exercise, **then** the main button stays at the same place. Check: browser
13. **Given** a phone with two people and one in the workout, **then** the name of the person is on the screen. Check: browser
14. **Given** 200 %, **then** the main button is visible and all controls can be reached. Check: browser

## Out of scope

- The list of exercises to add (#305); until then "Add exercise" opens today's add dialog.
- Voice, lock-screen timers and notifications.

## Deviations

- A typed number (`Stepper` and `ValueField`) is now committed when the field is left, not only with Enter, because the iPhone number pad has no Enter. Escape discards; an empty or unchanged value keeps the old one. The main button, the faces and "Exercises" take over a value that is still being typed before they act, so it is logged, and for the right person. Added while working on this task.
- In the magic button styles the faces are still the carousel, so that the swipes work; it now selects on a tap and shows the name under each face. The floating button sits above the dock. Up is "Log set" also after the planned sets; Right goes to the next exercise or asks to finish.
- "One more set" is a button right below the set rows.
- The list of the exercises sheet shows every step of the workout, also those from before the person joined.
- With more than one person on the phone, a new best names the person too ("Dani · New best: 55 kg × 10"), and the toast of a logged set says "Set 2 logged for Kim".
- "Undo" is offered for sets saved with one tap and with "Log 10 min", not after "Stop set". While the question about changed settings is open, the toast waits for the answer.
- The 800 ms lock holds for every press of the main button, not only for logging.
- "Other options" and "Finish workout now" are gone: the options are in "Machine and options", finishing is in the exercises sheet.
- A first set on a machine exercise without a machine here creates the machine silently; a proposal for another exercise stays in "Machine and options".
- The exercise and person on the screen are kept in `localStorage`, so a reload and "Continue" lead back to the same place.
- Back from the workout goes to Today also when another screen was opened before it; an app that opens on a running workout puts Today below it in the history.
- "Log 10 min" starts a set in the past. Who saw which exercise is therefore judged by when a set ended; before, minutes logged this way hid the exercises above it.
- `Button` got the optional prop `live` for a label that changes, `PersonChips` changes captions in place, and the dock's button row wraps at large sizes.
- Follow-up on layout gaps. In the magic button styles "Exercises" is in the dock, not on the page, and the floating button lies in the dock beside it, between the rest and the steppers; it no longer covers anything or moves. When the dock is narrow for the text size (from about 130 % on a 390 px phone), steppers share a row, rest bar, dock buttons, exercise name, faces and toast are smaller than the UI size asks for, so that name, reps, weight and the main button fit at 200 %.
