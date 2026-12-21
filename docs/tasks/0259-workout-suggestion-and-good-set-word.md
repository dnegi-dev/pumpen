# 0259 – Workout: suggestion with its reason, and a word when a set beats last time

| Field | Value |
| --- | --- |
| Issue | #259 |
| Related | [0253 design](0253-workout-experience-design.md#4-earlier-performance-and-suggestions), [0195](0195-core-workout-summary-and-bests.md) |

## Goal

Before the first set of an exercise the owner sees a suggested load and reps with one sentence why, already filled in, and can go back to last time's values with one tap. After a set that beat last time, one short line says so.

## Context

After #258 the workout shows a set table with last time per set and prefills from last time. #255 adds `progression::suggest`, `session_before` and `gain`; #254 adds `AppSettings.suggestions`. `stats::bests` tells whether a set is a personal best. `Card`, `Button` and `Toast` exist in `pumpen-ui`.

- **Dependencies:** #258 (chain W, same file), #255.
- **Files:** `pumpen-web/src/screens/workout.rs`, `pumpen-web/src/screens/settings.rs`. `stats.rs` is only read.

## Design

- **Suggestion card:** when `suggestions` is `Show`, the person has no set on the step in this workout and no running set, and `suggest` returns `Some`, a `Card` with title "Suggested: 62.5 kg × 10" (or "Level 9 × 12") shows between the header and the values. Its text is the reason:
  - `AllHit`: "Last time all 3 sets reached 10 at 60 kg, so one step up."
  - `SomeShort`: "Last time 10, 9, 8 at 60 kg: same weight, aim for 10 on every set."
  - `ShortTwice`: "Twice well below 10 reps at 65 kg, so one step down."
  - `TopOfList` / `BottomOfList`: "60 kg is the heaviest (lightest) on this list."
  - `LongBreak`: "Last time was 7 weeks ago, so the same weight."
- **Prefill:** with a suggestion, set 1 is prefilled with it instead of last time's set 1. The card's plain button "Use last time's" sets the values to last time's set 1 and hides the card for this step until the screen reloads. The card goes away when the set starts.
- The weight list is the machine's list, or `default_weights` for a free-weight step, the same list the load field uses.
- **Good set:** after a set is stopped and saved, compare it with last time's set of the same number via `gain`, and with `stats::bests`. Show a `Toast` for 3 s: "New best: 80 kg × 8" if it is a best, else "Set 2: 1 rep more than last time", "Set 2: 2.5 kg more than last time", "Set 2: 1 level more than last time" or "Set 2: 0:10 longer than last time". Nothing otherwise.
- **Settings → App:** row "Suggestions" (Show / Hide), a `Dialog` with a `Choice`, caption "Suggests the first set from your last two workouts".

## Acceptance criteria

1. **Given** last time 60 kg × 10, 10, 10, target 3 × 10 and Show, **when** the exercise opens, **then** the card says "Suggested: 62.5 kg × 10" with the AllHit reason, and the fields show 62.5 kg and 10. Check: phone
2. **Given** that card, **when** "Use last time's" is tapped, **then** the fields show 60 kg × 10 and the card is gone. Check: phone
3. **Given** Hide, **when** the exercise opens, **then** no card shows and the fields show last time's set 1. Check: phone
4. **Given** a first-time exercise or a Duration exercise, **when** it opens, **then** no card shows. Check: phone
5. **Given** set 2 at 60 kg × 11 where last time's set 2 was 60 kg × 10, **when** it is stopped, **then** "Set 2: 1 rep more than last time" shows for about 3 s; **given** a worse set, **then** nothing shows. Check: phone
6. **Given** each `Reason`, **when** its text is formed, **then** it reads as above. Check: test (the text function)
7. **Given** dark mode and 200 %, **when** the card shows, **then** it fits 390 px and stays readable. Check: phone
8. **Given** the workspace, **when** fmt, clippy, tests and the trunk build run, **then** they pass. Check: test

## Out of scope

- Suggestions for later sets, rep ranges, editing the plan.
- Any change to the summary's bests.

## Deviations

- The good-set word has its own `Toast` of 3 s on the workout screen, because the shell's toast fades after 2 s and lives in `app.rs`. When a word shows, the plain "Set N logged" toast is left out so the two do not overlap.
- The suggestion also counts as shown only while the person has no set of any kind (running or stopped) on the step in this workout; going back to a done step therefore shows no card.
- "Use last time's" is remembered per person and step in memory only, as the spec says ("until the screen reloads").
- The two boundary reasons read "60 kg is the heaviest on this list." and "60 kg is the lightest on this list." (the spec wrote "heaviest (lightest)").
- A "New best" wins over a gain; the best is read with `stats::bests` over all sets of the workout and `earlier_sets`, and counts only when the set just stopped is the best.
- Fixed a misplaced doc comment from #258 (`go_to_open` sat between the comment of `next` and `next`).
