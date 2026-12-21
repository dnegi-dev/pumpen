# 0253 – A friendlier running workout: sets one by one, more than planned, time, last time and suggestions, rest countdown (design)

| Field | Value |
| --- | --- |
| Issue | #253 (design, no code) |
| Related | [0193 design](0193-workout-flow-and-results-design.md), [0197](0197-core-last-time-rest-and-finish.md), [0199](0199-workout-last-time-and-timers.md), [0200](0200-workout-fix-a-set-and-finish.md), [0206](0206-workout-follows-navigation-setting.md), [0221](0221-backup-reminder-and-font-sizes.md), [0222](0222-scroll-hint-and-full-screen.md), [0226](0226-workout-finish-only-at-the-end-with-tap-bar.md), [0229 design](0229-tables-and-charts-design.md), [0234](0234-ui-calendar-grid-table-and-step-nav.md), #247 (results design, second designer), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner asked for a better running workout: every set recorded one by one, doing more than the plan says, time shown as a picture and not only as text, earlier results with a suggestion for today, a rest display that says how long the rest still lasts, and a friendlier screen. This design checks what 0193 already delivered, looks at good gym apps, and plans only what is still missing. Tasks #254 to #259 build it.

## What already exists, and what is still missing

Read from the code on `main` at `efe1ffb` (`pumpen-core/src/logging.rs`, `stats.rs`, `pumpen-web/src/screens/workout.rs`, `pumpen-ui`).

| Owner's point | Already there | Still missing or clumsy |
| --- | --- | --- |
| Every set recorded one by one | Each set is its own `Set` record with values, `started_at` and `stopped_at`; a "Logged" `MenuGroup` lists today's sets of the exercise; a tap fixes or removes one (0200). | (1) **A reload loses the place.** The step a person stays on after a set is the in-memory `cursor`. After a reload or a discarded tab, `current_step` takes the first step *without any set*, so a person with 1 of 3 sets jumps to the next exercise. (2) Planned sets that are not done yet are invisible; the list shows only what is done, without last time's value for the same set. |
| Doing more than planned | Start works on a step whose target is reached; "Add a machine" and "Add from the library" add exercises (0199). | (1) The caption then reads "set 4 of 3" and the status "3 of 3 done · Hold → for Leg press" hides that another set is possible. (2) An exercise that was left cannot be reopened: "Do another first" lists only open steps. (3) After a changed weight, the next set's prefill jumps back to last time's weight (the prefill takes last time's next set even when the owner deliberately went heavier). |
| Time visualised | Text only: "Set 2 running · 0:42", "Rest 1:24 · Ready", carousel captions. | No picture of time: no ring, no sense of how far the rest is, no workout duration, no overview of how far through the plan the person is. |
| Earlier performance, maybe suggestions | "Last time: 60 kg × 10, 10, 8 · 12 Dec" caption; prefill from last time (0197, 0199); bests on the summary (0195, 0201). | No per-set comparison during the workout, no suggestion. The overview excluded "automatic progression"; the owner now asks for it, so this design proposes a transparent suggestion (see the overview change below). |
| Rest with how long it still lasts | Count-up "Rest 1:24" and "· Ready" at the phone-wide Rest reminder (Off, 60, 90, 120, 180 s); one vibration on Android when the screen is on (0199). | No countdown ("1:06 left"); no way to stretch or shorten one rest; the screen may lock during the rest, so the reminder is missed; no sound. |
| Friendlier interface | Status line, captions, `ValueField`s, a list of logged sets. | Four captions stacked under the heading compete; the words "Hold ↑ to start" and "Hold → for …" show even with the tap bar (0206), where nothing is held; nothing acknowledges a good set. |

Met already, not redone: last time's values and caption, prefill from last time, set and rest timers as text, the Rest reminder setting, free-weight steps, "Do another first", fixing a set, finishing with running sets, the summary. [0226](0226-workout-finish-only-at-the-end-with-tap-bar.md) (Finish only at the end with the tap bar) is in flight in PR #246 and is kept as it is.

## Market research

Only pages opened on 2026-12-21 are used. Hevy's own feature and help pages (hevyapp.com, help.hevyapp.com) answered 403 and the Gym Hero listing 404, so nothing from them is used; a claim below about an app comes only from the URL in its row. The Counterpoint says where pumpen's constraints change the answer: a phone PWA, offline, no account and no server, magic button or tap bar ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md)), generic components ([ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)).

| Source (opened) | What it shows | What pumpen takes | Counterpoint |
| --- | --- | --- | --- |
| [Hevy, App Store](https://apps.apple.com/us/app/id1458862350) | "See last session's weights and reps for every exercise, right where you need them"; "automatic rest timers between sets"; set types (warm-up, drop, failure) | Last time per set, next to today's value | Set types add a choice to every set; not built (fast logging is quality goal 1). |
| [Strong, App Store](https://apps.apple.com/us/app/id464254577) | "Built in Auto Countdown Timer"; release 6.5.0 "Live Activity and Dynamic Island support for rest timers"; warm-up calculator; sets tagged Warm Up, Failure, Drop | A rest that counts down, started by the set itself | Live Activity and Dynamic Island are native only; a PWA keeps the screen on instead (Wake Lock). |
| [JEFIT rest timer](https://www.jefit.com/features/rest-timer) | Default rest plus per exercise; "+/−" adds or removes 15 s while it runs; "The timer can't be paused"; counts down out loud; Live Activity shows the remaining rest | Countdown with −15 s / +15 s for this rest, no pause | Voice and lock-screen display need native APIs; pumpen gives a short beep only while the screen is on, and keeps the screen on. |
| [JEFIT progressive overload](https://www.jefit.com/features/progressive-overload) | Each set "pre-filled with what you did last time"; a suggestion of weight and reps "appears before you lift"; increases of "2.5–5%"; "you can override any suggestion" | Suggestion before the first set, overridable; last time per set | Its rule depends on goal, experience and effort ratings that pumpen does not store; pumpen's rule uses only reps and load, and shows it. |
| [Boostcamp auto progression](https://www.boostcamp.app/features/auto-progression) | Fixed reps: all working sets hit the target → one weight step up; rep ranges: reps rise to the top, then weight; "If only some sets fall short, the weight holds"; not for "time, distance" or cardio; "Targets are ready when you open the workout" | The core of pumpen's rule: all sets hit → next weight on the list; some short → hold; no suggestion for time-only exercises | Its step size is a setting; pumpen already has a weight list per machine and kind (ADR 0005), so "next value on the list" is the step and needs no new setting. |
| [Liftosaur overview](https://www.liftosaur.com/blog/posts/liftosaur-overview/) | Values prefilled, "you mostly tap the check icon"; a rest timer after each completed set; shows that "it will increase the weight next time"; the program text is rewritten at the end | Say *why* the number changes | Rewriting the plan changes data the owner did not ask to change; pumpen suggests per workout and never edits the plan. |
| [StrongLifts rest timer](https://support.stronglifts.com/article/25-rest-timer) | Starts when a set is logged; "counts up from 0:00"; 3 min after a successful set, 5 min after a failed one; extra reminder times; a banner when rest is done | Keep counting after the target ("Ready · +0:12") | Different rest after a failed set needs a judgement of "failed"; left for later. A banner outside the app needs notifications, which pumpen cannot schedule offline. |
| [StrengthLog timer](https://help.strengthlog.com/help-article/how-to-use-the-timer) | Two buttons add or remove 30 s; per exercise rest; options for "a progress bar, a count-up option, and an XL timer view" | A large, visual rest display | Per-exercise rest is left for later (see Not built). |
| [Setgraph, App Store](https://apps.apple.com/us/app/setgraph-gym-workout-tracker/id1209781676) | "Swipe to replicate previous sets"; timers start automatically after a set; "Next Set Due" notification; Lock Screen and Dynamic Island | Repeat the previous set with no input (pumpen's prefill already does this) | Notifications and lock-screen timers are native; not possible offline in a PWA. |
| [Fitbod, App Store](https://apps.apple.com/us/app/id1041517543) | "Adaptive AI learns from your edits to its workout recommendations"; a reviewer mentions "a countdown between sets" | That a countdown between sets is expected | An AI that builds workouts is a black box; the owner plans his own workouts. Not built. |
| [MDN, Screen Wake Lock API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Wake_Lock_API) | Keeps the screen from "turning off, dimming or locking"; released when the document "becomes inactive" and must be requested again on `visibilitychange`; "Baseline 2025"; HTTPS only | Keep the screen on during a workout; ask again when the page comes back | — |
| [WebKit bug 254545](https://bugs.webkit.org/show_bug.cgi?id=254545) | Resolved: Wake Lock "now works in Home Screen Web Apps on iOS and iPadOS 18.4" | Wake Lock works for the installed PWA on a current iPhone | Older iOS: nothing happens; the setting says "if the phone allows it". |
| [MDN, Navigator.vibrate](https://developer.mozilla.org/en-US/docs/Web/API/Navigator/vibrate) and [caniuse, Vibration](https://caniuse.com/vibration) | "Sticky user activation is required"; Safari on iOS "Not supported", Chrome for Android supported | Vibration stays Android only, as today | — |

What pumpen learns, in short: the good apps all prefill last time, count the rest down with a quick ±15 s, start it by logging the set, and show progress per set. The ones that suggest weights either explain a simple rule (Boostcamp, Liftosaur) or use opaque AI (Fitbod). pumpen takes the simple rule and shows it in words. It does not copy anything native: lock-screen timers, notifications, voice or watch apps.

## Principles

1. **Show the plan, fill it in set by set.** The set table shows every planned set with last time's value, today's value and the next one, so a set is a row that gets done.
2. **Time as a picture, words alongside.** A ring shows how much of the rest is left; its centre and caption say it in words, so nothing depends on the ring or on color.
3. **Suggest, never decide.** A suggestion always shows its reason in one sentence, comes from a pure function with fixed rules, prefills only the first set and can be turned off. The plan is never changed.
4. **More is always allowed.** An extra set or a return to an earlier exercise is one action, and the screen says so.
5. **Calm.** Good sets get one short line; worse sets get nothing. No red, no streaks.
6. **Words follow the navigation style.** "Hold ↑" only with the held magic button; "Tap Start set" with the bar; "Swipe ↑" with the instant button.

## Design

### The screen at 390 px

During a rest, tap bar style ([0206](0206-workout-follows-navigation-setting.md)), one person:

```text
┌──────────────────────────────────────┐
│        ( A )   ( B )   ( C )         │ Carousel, captions "1:06 left", "Ready", "0:42"
│                                      │
│              ╭───────╮               │
│            ╱    1:06   ╲             │ ProgressRing: 2/3 of the ring filled
│           │   left of   │            │ centre: remaining time, caption "left of 1:30"
│            ╲   1:30    ╱             │
│              ╰───────╯               │
│        [ −15 s ]     [ +15 s ]       │ Buttons, this rest only
│  Set 2 of 3 done · next: set 3       │ status line in words
│                                      │
│  Leg press                           │ Heading
│  Machine 4 · Exercise 2 of 5 · 38 min│ one caption: machine, place, workout time
│  ■ ▣ □ □ □                           │ SegmentBar: done, current, open (glyphs, not color)
│                                      │
│  Reps   ‹  10  ›                     │ ValueField (as today)
│  Weight ‹ 62.5 kg ›                  │ ValueField (as today)
│                                      │
│  Set    Last time     Today          │ Table (#234), rows tappable to fix
│  1      60 kg × 10    62.5 kg × 10 ✓ │
│  2      60 kg × 10    62.5 kg × 9 ✓  │
│  3      60 kg × 8     next           │
│                                      │
│  Go to exercise                      │ plain button (was "Do another first")
├──────────────────────────────────────┤
│  Back      Start set    Next exercise│ tap bar (0206, 0226)
└──────────────────────────────────────┘
```

Before the first set of an exercise, with a suggestion:

```text
│  Leg press                           │
│  Machine 4 · Exercise 2 of 5 · 31 min│
│  ■ ▣ □ □ □                           │
│ ┌──────────────────────────────────┐ │
│ │ Suggested: 62.5 kg × 10          │ │ Card
│ │ Last time all 3 sets reached 10  │ │ reason in one sentence
│ │ at 60 kg, so one step up.        │ │
│ │            [ Use last time's ]   │ │ plain button: back to 60 kg × 10
│ └──────────────────────────────────┘ │
│  Reps   ‹  10  ›                     │ prefilled with the suggestion
│  Weight ‹ 62.5 kg ›                  │
│  Set    Last time     Today          │
│  1      60 kg × 10    next           │
│  2      60 kg × 10    —              │
│  3      60 kg × 10    —              │
│  Tap Start set                       │ status line (bar style)
```

While a set runs, the ring shows the set's time instead: for a set with reps the ring has no fill and the centre shows "0:42" with the caption "set 3"; for a Duration exercise the ring fills toward last time's time for the same set ("0:42 of 1:30"), and past it the caption says "longer than last time". The status line says "Set 3 running".

Order on the screen, top to bottom: carousel, time (ring and its buttons), status line, exercise header, suggestion (only before the first set), values and machine settings, set table, secondary actions. The time sits near the top because it is what the owner looks at between sets; the values sit near the thumb.

### 1. Every set one by one

- **Set table** in place of the "Logged" list: a `Table` ([0234](0234-ui-calendar-grid-table-and-step-nav.md), #234) with the columns Set, Last time, Today. One row per set number from 1 to the largest of: the step's target sets, today's sets (done and running), and last time's sets.
  - Last time: last time's set with the same number (`last_time` order), "—" if none.
  - Today: the stopped set's value with "✓"; "running 0:42" for the running set; "next" for the next set; "—" for later ones.
  - Set: the number; numbers above the target read "4 · extra".
  - A tap on a done row opens the existing fix-a-set `Dialog` (0200); a tap on another row does nothing.
  - At 200 % the table reflows as #234 specifies (column titles in front), so it never scrolls sideways.
- **The place survives a reload.** New core rule `resume_step`: when a person has no running set and no in-memory cursor, the step of their newest live set is shown again if it has fewer stopped sets than its target and no skip of theirs. Otherwise the first open step, as today. No new record and no format change.

### 2. Doing more than planned

- **Extra set:** Start on a step whose target is reached starts set 4 as today. The caption says "Set 4 · extra", the table adds the row, and the status line after the target says "3 of 3 done · Start set adds one more" (words by navigation style), next to the rest ring.
- **Back to an exercise:** "Do another first" becomes **"Go to exercise"**. Its `Dialog` lists the person's open steps first (as today), then a group "Done" with the steps that have sets, each with a value "3 of 3". Choosing one sets the person's cursor; Start adds a set there; Next exercise goes back to the first open step, as for an open step chosen today. Nothing is saved by the choice.
- **Prefill follows a deliberate change.** New prefill rule for the second and later sets: if the previous set done now has the same load as last time's set with the same number, follow last time's next set (as today, so pyramids still work); otherwise keep the load of the previous set done now, with last time's next reps if last time had that set, else the previous set's reps.
- Adding exercises stays as it is ("Add a machine", "Add from the library").

### 3. Time as a picture

- **`ProgressRing`** (new, `pumpen-ui/src/feedback.rs`): rest countdown, a running Duration set toward last time, or a plain ring with the elapsed time.
- **`SegmentBar`** (new, same module): one segment per step the person sees; done = filled with "✓", skipped = outlined with "–", current = thick outline and raised, open = outlined. With more than 12 steps the glyphs are dropped and only the shapes stay; the caption "Exercise 2 of 5" next to it carries the meaning in words.
- **Workout time:** the header caption ends with the minutes since the workout started ("38 min"), computed from `started_at` like every other time on this screen.
- Charts of past time (set and rest durations over a workout) belong to the summary and history, owned by #247; not here.

### 4. Earlier performance and suggestions

- **Last time per set** in the table (point 1). The "Last time: …" caption stays only while the table is empty, which avoids saying it twice.
- **Suggestion** for the first set of an exercise, computed by `progression::suggest` (pure, `pumpen-core`, natively tested). It looks only at the person's last two workouts with this exercise.

  The rule, in order (all thresholds are assumptions, marked A1 to A5):

  1. **No last time** → no suggestion; the table shows "—".
  2. **Duration exercise** → no suggestion (Boostcamp also leaves out time and cardio).
  3. **Working load** = the heaviest weight (or highest level) of last time; its sets are the working sets; lighter sets count as warm-up and are ignored (A1).
  4. **Long break:** last time is 6 weeks ago or more → the same load and the target reps; reason "Last time was 7 weeks ago, so the same weight." (A2)
  5. **All hit:** at least as many working sets as the step's target sets, and every working set has at least the target reps → the **next value on the weight list** (machine list, or the default list for free weights, ADR 0005), or level + 1 up to 30, with the target reps. Reason "Last time all 3 sets reached 10 at 60 kg, so one step up." At the top of the list: the same load, reason "60 kg is the heaviest on this machine's list." (A3: one list step, whatever its size.)
  6. **Well short twice:** in both of the last two workouts the best working set at this same load had at least 3 reps fewer than the target → the **previous value on the list**, target reps. Reason "Twice well below 10 reps at 65 kg, so one step down." (A4: 3 reps, two workouts.)
  7. **Otherwise (some short):** the same load, the target reps. Reason "Last time 10, 9, 8 at 60 kg: same weight, aim for 10 on every set." (A5: Boostcamp's "the weight holds".)

  The reason text comes from a `Reason` value the core returns, with the numbers in it, so the screen only formats it. The suggestion shows on a `Card` above the values before the first set and **prefills the first set**; the card's plain button "Use last time's" puts back last time's set 1. After the first set is started the card goes away; the table keeps the comparison.
- **A word for a good set:** after Stop, a `Toast` for 3 s when the set beats last time's set with the same number: "Set 2: 1 rep more than last time", "Set 2: 2.5 kg more than last time", or "New best: 80 kg × 8" when `stats::bests` says so. Nothing when it is the same or worse. Pure helper `progression::gain`.
- **Setting:** Settings → App → "Suggestions" with Show (default) and Hide. Hide shows no card and prefills last time's values as today.

### 5. Rest: how long it still lasts

- **Countdown:** when the Rest reminder is set, the ring counts down from the reminder: centre "1:06", caption "left of 1:30". At zero the centre says "Ready" with a "✓", the ring is full, and the caption counts on: "+0:12 over". The carousel captions say "1:06 left" and "Ready" instead of "Rest 1:24".
- **−15 s / +15 s:** two buttons under the ring change **this rest only** (JEFIT, Hevy); the target never goes below 15 s or above 10 min (A6). The change is kept in memory per person and resets with the next set; it is not saved (A7: a reload during a rest forgets the ±15 s).
- **Rest reminder Off:** no ring and no buttons; the status line counts up as today.
- **Reminder at the end:** the existing vibration (Android) plus, when the new setting "Rest sound" is On, two short beeps made with Web Audio, only while the page is visible. The audio is set up on the first Start or Stop of the screen, which is a user action, so the browser allows it (A8: iOS may mute it in silent mode; the setting's caption says so).
- **Screen stays on:** new setting "Screen during a workout" with Keep on (default) and Normal. With Keep on the workout screen asks for a screen Wake Lock, asks again when the page becomes visible, and releases it when it leaves the screen. Feature-detected; nothing shows where it is missing.
- **In the background:** times are computed from timestamps, so a locked phone shows the right rest at once when it comes back (as today). No notification (see Not built).

### 6. Friendlier

- One caption line instead of four ("Machine 4 · Exercise 2 of 5 · 38 min"); "Instead of …" stays its own line when a step was replaced.
- Status words by navigation style: held magic button "Hold ↑ to start", "Hold → for Leg press"; instant magic button "Swipe ↑ to start", "Swipe → for Leg press"; tap bar "Tap Start set", "Next exercise: Leg press".
- The `Toast` for a good set (point 4).
- The ring and the table give the eye two fixed places: time on top, sets below.

### Empty states and edge cases

| Situation | What shows |
| --- | --- |
| First time with an exercise | No suggestion; table "Last time" column "—"; caption "First time" while the table is empty |
| Rest reminder Off | No ring during rest; count-up "Rest 1:24" as today; no ±15 s |
| Running set with reps | Ring without fill, centre "0:42", caption "set 3" |
| Duration set, no last time | Ring without fill, centre time |
| Last time longer than 6 weeks ago | Suggestion with the same load and the long-break reason |
| Top or bottom of the weight list | Same load, the reason names the end of the list |
| Several people | Ring, table and suggestion are those of the person in the middle; carousel captions show the others' rest |
| Wake Lock missing (iOS before 18.4, old Android) | Nothing; the setting's caption says "if the phone allows it" |
| A step without a machine that is not free weight | As today ("This exercise has no machine yet."); no ring, no table |

### Dark mode, size and accessibility

- Ring and segments use the existing tokens (`--pu-accent`, `--pu-border`, `--pu-muted`, `--pu-text`); no new colors. Done and Ready are marked by "✓" and words, current by a thicker outline; nothing by color alone.
- Sizes in `rem`. The ring's diameter is `min(9rem, 60vw)` (A9) so it stays inside 390 px at 200 %; the centre text uses `--pu-text-large`. Buttons are at least 44 × 44 px.
- At 200 % the page scrolls (0222) with the time at the top; the `Table` reflows (#234). The bottom bar clipping at 200 % is bug #242, not part of this design.
- The ring has `role="img"` and an `aria-label` such as "Rest, 1 minute 6 seconds left of 1 minute 30"; it is not a live region, so it does not speak every second. The status line, which changes only on events, is already announced.

### Data and pure functions

No new record and no format change except three new `AppSettings` fields, all with serde defaults so old data reads unchanged.

| Function (pumpen-core) | Task | Purpose |
| --- | --- | --- |
| `logging::resume_step(workout, person, sets, skips) -> Option<RecordId>` | #254 | The step to come back to after a reload (point 1) |
| `logging::set_rows(target_sets, running, done_now, last_time) -> Vec<SetRow>` | #254 | Rows of the set table with number, last time, today, state, extra |
| `logging::rest_left(rest_ms, reminder, adjust_ms) -> Option<RestLeft>` | #254 | `Left(ms)` or `Over(ms)`; `None` when the reminder is off; target clamped to 15 s … 10 min |
| `logging::prefill` (changed) | #254 | Keeps a deliberately changed load (point 2) |
| `AppSettings.rest_sound: RestSound { Off, Beep }`, `screen: WorkoutScreen { KeepOn, Normal }`, `suggestions: Suggestions { Show, Hide }` | #254 | The three new settings; defaults Off, KeepOn, Show |
| `progression::suggest(input) -> Option<Suggestion>` | #255 | The rule above, with `Suggestion { load, reps, reason: Reason }` |
| `progression::gain(set, last_same_number, measure) -> Option<Gain>` | #255 | More reps, more load or longer than last time's set with the same number |

All values are integers (`Grams`, ms, levels), as ADR 0005 asks.

### Components (pumpen-ui)

Both in `feedback.rs`, which no other open task touches. No domain words (ADR 0010); a domain-word test guards the module, as in `chart.rs`. No chart component is added: the line and bar charts of #233 and #249 are not needed in the workout.

- **`ProgressRing`**: props `fraction: Signal<Option<f64>>` (0.0 to 1.0; `None` draws the outline only), `value: Signal<String>`, `caption: Signal<String>`, `done: Signal<bool>` (full ring and a "✓" before the value), `label: Signal<String>` (the `aria-label`). Inline SVG, no JavaScript library.
- **`SegmentBar`**: props `segments: Signal<Vec<Segment>>` with `Segment { state: SegmentState::{Done, Current, Open, Skipped} }`, `label: Signal<String>` (the `aria-label`, for example "Exercise 2 of 5, 1 done").

`Table` comes from #234 and `Card`, `Toast`, `Button`, `Dialog` exist already.

## Not built, and why

- **Notifications or an alarm while the phone is locked.** A PWA without a server cannot schedule a local notification, and push needs a server and an account. pumpen keeps the screen on instead and computes every time from timestamps.
- **Lock-screen timers, Dynamic Island, watch apps, voice countdown.** Native only (Strong, JEFIT, Setgraph).
- **Rest time per exercise, saved.** JEFIT, Hevy and StrengthLog have it. It needs a field on the exercise and a row on the exercise hub, a screen owned by #247's tasks right now. ±15 s covers the common case; a later task can add it.
- **Longer rest after a missed set** (StrongLifts). "Missed" would be a guess from reps; later, if the owner wants it.
- **Set types (warm-up, drop, failure), RPE or RIR.** Each adds a choice to every set; fast logging comes first. Warm-up sets are handled by the rule (lighter sets are ignored).
- **AI-built workouts and adaptive plans** (Fitbod). A black box; the owner plans his own training.
- **Changing the plan automatically** (Liftosaur rewrites the program). The suggestion is per workout; the plan changes only when the owner edits it.
- **Rep ranges in the plan** (double progression). Plans have one target reps value; a range would change the plan format. The rule uses the target as the bar.
- **Suggestions for Duration (time-only) exercises.** No clear rule; Boostcamp leaves them out too.
- **Charts in the workout.** Charts of results are #247's area (summary, history, trends, exercise progress).
- **Log with Down alone** (0193 P2). Still open; unchanged here.

## Overview change

`docs/architecture/overview.md` listed "Smart suggestions: no automatic progression and no AI coaching" as out of scope for v1. The owner asked for suggestions on 2026-12-21. This PR changes the line to: suggestions follow a fixed rule shown in words and never change data on their own; no AI coaching. 0193's "Out of scope" line on automatic progression is superseded by this design.

## Tasks

| # | Title | Depends on | Files touched | Model |
| --- | --- | --- | --- | --- |
| [#254](0254-core-resume-set-rows-rest-left.md) | Core: resume mid-exercise, set rows, rest countdown and workout settings | — (after #244 if that runs, same file) | `pumpen-core/src/logging.rs`, `pumpen-web/src/screens/start.rs` | Sonnet |
| [#255](0255-core-next-set-suggestion.md) | Core: next-set suggestion with a rule the owner can read | #231 (`lib.rs`) | `pumpen-core/src/{progression.rs (new), lib.rs}` | Sonnet |
| [#256](0256-ui-progress-ring-and-segment-bar.md) | UI: progress ring and segment bar | — | `pumpen-ui/src/feedback.rs` | Sonnet |
| [#257](0257-workout-rest-countdown-and-screen-on.md) | Workout: rest countdown ring, ±15 s, screen kept on, rest sound | #254, #256, #226 | `pumpen-web/src/screens/{workout.rs, settings.rs}` | Sonnet |
| [#258](0258-workout-set-table-and-extra-sets.md) | Workout: set table with last time per set, extra sets, back to a done exercise | #257 (chain W), #234 | `pumpen-web/src/screens/workout.rs` | Sonnet |
| [#259](0259-workout-suggestion-and-good-set-word.md) | Workout: suggestion with its reason, and a word when a set beats last time | #258 (chain W), #255 | `pumpen-web/src/screens/{workout.rs, settings.rs}` | Sonnet |

Order:

- **Wave 1, in parallel:** #254, #255 (once #231 is merged), #256. They share no file.
- **Chain W, one worker:** #257 → #258 → #259, all in `screens/workout.rs`. #257 starts after #226 (PR #246, also `workout.rs`) is merged.
- `settings.rs` is touched by #257 and #259 (same chain) and maybe by #244; run #244 before or after, not beside. `logging.rs` is touched by #254 and #244 (`UiScale`); same rule.
- No file of #247's tasks (#248 to #252: `stats.rs`, `chart.rs`, summary, history, exercise screens) is touched; `stats::bests` is only read.

## Open questions

Each has the default this design uses.

1. **Prefill the first set with the suggestion, or only show it?** Default: prefill, with "Use last time's" one tap away, as Boostcamp and JEFIT have the targets ready before the first set.
2. **Thresholds A1 to A9.** Defaults as written; each is a named constant in the core so it can change in one place.
3. **Keep the ±15 s for the next rests of the same exercise?** Default: no, this rest only.
4. **Rest sound default?** Default: Off, because the gym is loud and others are near.
5. **Screen kept on by default?** Default: Keep on; a workout is short and the rest reminder is useless on a dark screen.

## Out of scope

- Summary, history, trends and the exercise progress screen (#247 and its tasks).
- Any change to the magic button's moves or to ADR 0009/0012.
- Creating per-exercise rest times or rep ranges (see Not built).

## Deviations

none
