# 0193 – The running workout end to end, and how results are shown (design)

| Field | Value |
| --- | --- |
| Issue | to be created (design, no code) |
| Related | [0170 design](0170-exercise-gym-mapping-design.md), [0140](0140-navigation-redesign.md), [0174](0174-exercises-library-and-hub.md), [0178](0178-workout-adapts-to-gym.md), [0190](0190-people-management.md) and [0191](0191-workout-without-background-color.md) (open in PR #192), [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner runs a workout from the first set to the last with one hand and without typing in the common case: the values of last time are already there, the screen says what is happening (a set is running, rest since 1:24, next exercise), and a wrong set can be fixed. After the workout he sees what was done and what improved, and later he finds every past workout and the progress of each exercise as a simple chart. This task is the design only; tasks 0195 to 0203 implement it.

## Current state

Read from the code at `fbfb59d`.

### How a workout runs today

| Moment | What happens | Where |
| --- | --- | --- |
| Start | Start workout picks the gym, today's group in the avatar carousel and a plan; the bar's Next calls `Workout::start`, saves it, sets `AppState.active_workout` and opens `Screen::Workout(id)`. Each plan step becomes a `Step` with the machine resolved for the gym (0172). | `pumpen-web/src/screens/start.rs`, `pumpen-core/src/workout.rs` |
| Load | The screen loads the workout, every person, machine, exercise, machine setting, and the sets and skips **of this workout only** (`load` filters `s.workout == id`). | `screens/workout.rs`, `load` |
| Who | A `Carousel` of all people; the one in the middle is the active person, whose hold time drives the magic button. Swipe down joins, swipe up leaves (held). The screen is tinted in the person's color; [0191](0191-workout-without-background-color.md) removes the tint. | `Ctx::carousel_items`, `Tint` |
| What | `displayed_step` picks the person's step: the running set's step, else the step they stay on after a set (`cursor`), else the first step with neither a set nor a skip (`logging::current_step`). People who join late do not see earlier steps (`seen_by`). | `screens/workout.rs` |
| Values | Heading with the exercise name, caption "Exercise 2 of 5, set 1 of 3", the machine name, a `ValueField` for reps (1 to 50) and one for weight (the machine's list) or level (1 to 30), then the machine's setting fields. Duration exercises show no reps and no load. | `Ctx::content`, `reps_field`, `load_field` |
| Prefill | `Ctx::prefill`: the running set's values, else the **last stopped set of this person and exercise in this workout**, else the step's target reps and the first weight of the machine (level 1). | `Ctx::prefill` |
| Set | Magic button Up (held) calls `logging::start_set`, which saves a `Set` with `started_at` and empty values. Down (held) writes reps and load with `update_values`, calls `stop_set` (reps at least 1 unless Duration) and saves. If a machine setting was changed, the `Dialog` "Keep the changed settings?" follows (ADR 0008). The carousel then turns to the next person by `next_active` (next in group, same person, or longest rest). | `Ctx::start`, `Ctx::stop`, `turn_to_next` |
| Duration | No timer is shown while the set runs. After Down a `Banner` says "Time: 3 min 5 s" (`format_elapsed`). | `Ctx::stop` |
| Rest | Not shown anywhere. The data has it: the next `started_at` minus the last `stopped_at`. | — |
| Next | Right (held): after a logged set it clears the cursor; without a set on the step it saves a `Skip` (`logging::next_exercise`). | `Ctx::next` |
| Swap and add | A `Missing` step shows a `Banner` with a proposal, "Use …" and "Other options" (0178). "Add a machine" opens Identify(Pick) and adds a step. A step without a machine cannot log: "This exercise needs a machine first." | `Ctx::options_dialog`, `add_machine` |
| Fix a set | Not possible. A stopped set cannot be edited or removed. | — |
| End | A plain button "Finish workout" (or Right while confirming) shows "Finish the workout? 12 sets are logged. Hold the magic button to the right to finish." It refuses while any set runs: "Stop the running sets before you finish." `Workout::end` sets `ended_at` and `left_at`, then `replace(Screen::Home)`. | `Ctx::ask_finish`, `finish`, `finish_summary` |
| Resume | On launch `state::running_workout` finds the newest workout without `ended_at`, and `start_screen` opens it. The running set keeps its `started_at`, so nothing is lost. A workout forgotten for two days opens just the same. | `pumpen-web/src/state.rs` |
| After | Home. Ended workouts are not shown anywhere in the app; only the sets CSV (ADR 0004) lists them. | `screens/home.rs` |

### What is stored

| Record | Fields that matter here |
| --- | --- |
| `Workout` | `gym`, `plan`, `steps` (`exercise`, `machine`, `target_sets`, `target_reps`, `replaces`), `participants` (`person`, `joined_at`, `left_at`), `started_at`, `ended_at` |
| `Set` (`logging.rs`) | `workout`, `person`, `step`, `exercise` (the one actually done), `machine`, `reps`, `weight` (`Grams`) or `level` (`Level`), `settings` (snapshot), `started_at`, `stopped_at`, soft delete |
| `Skip` | `workout`, `person`, `step` |
| `Exercise` | `kind` (machine, dumbbell, barbell, other), `measure` (weight, level, duration), `muscles` |

Everything needed for summaries and charts is already stored: per set the values and both times, per workout the plan and the people. **No new record and no format change is needed.**

### Gaps

1. **Last time is not used.** `load` reads only this workout's sets, so the first set of every exercise starts at the target reps and the lightest weight on the list, not at what the person lifted last time. The owner swipes the weight up on every first set.
2. **No timers.** Neither the running set nor the rest is shown; a duration set shows its time only after it stopped.
3. **No undo.** A set stopped with the wrong weight stays wrong in every future prefill and chart.
4. **Ending is strict.** A running set of a person who walked away blocks "Finish"; there is no way to end a forgotten workout at the time training actually stopped.
5. **Free weights need a machine.** A dumbbell or barbell step without a machine cannot log, although `weights::default_weights` already has lists by exercise kind.
6. **Nothing after the workout.** No summary, no history, no personal bests, no progress, although the overview lists "Progress and PRs: personal records, charts and volume over time" as in scope for v1.

## Inspiration

Only sources that were opened on 2026-12-17.

| Source | What it shows | What pumpen takes |
| --- | --- | --- |
| [Hevy on the App Store](https://apps.apple.com/us/app/id1458862350) | "See last session's weights and reps for every exercise, right where you need them"; "automatic rest timers between sets"; "graphs for every exercise"; a yearly "PR badge when you beat your best of the year" | Last time's values in place, a rest timer that starts by itself, one graph per exercise, a badge for a best |
| [Strong on the App Store](https://apps.apple.com/us/app/id464254577) | "Built in Auto Countdown Timer to help record rest breaks"; "Advanced Statistics show your personal records and progression"; "graphs for Volume and 1RM Progression"; "calculate your one rep max and total weight lifted" | Volume and estimated 1RM as the two numbers that matter for weight exercises; a summary after the workout |
| [Fitbod on the App Store](https://apps.apple.com/us/app/id1041517543) | Logging "as simple as lifting the actual dumbbell"; a reviewer: "There is also a countdown between sets"; a reviewer asks for "a tab or something to locate your personal records" | Logging must not need typing; bests must be easy to find, not hidden in charts |
| [Gentler Streak on the App Store](https://apps.apple.com/us/app/gentler-streak-fitness-tracker/id1576857102) | "No scores to chase, no rings to close"; "Rest days keep your streak alive"; a daily, 10-day or 30-day view | Calm presentation: a headline and a trend, no streaks, no scores, no red for "worse" |
| [One-repetition maximum, Wikipedia](https://en.wikipedia.org/wiki/One-repetition_maximum) | Epley `w × (1 + r/30)`; Brzycki `w × 36 / (37 − r)`; "The formulas greatly diverge after about 10 reps" | Epley, only for 1 to 10 reps |

Apple's Fitness and Watch user guide pages that were opened listed only topic titles, so they are not used. JEFIT was not opened for this design.

## Design

### Principles

1. **Zero typing in the common case.** Every value is pre-filled from last time; a change is one swipe on a `ValueField`.
2. **The phone tells the state.** One large line says what is going on: "Set running 0:42", "Rest 1:24", "Up next: Leg press".
3. **One headline, details on demand.** Summary, history and progress each lead with a count or one number; lists and charts sit under a `Disclosure` or one tap away.
4. **Calm.** No streaks, scores or red "worse" values. A best is celebrated; a lower value is just shown.
5. **Gestures stay as ADR 0009 says,** with the one explicit amendment below for fixing a set.

### The running workout, phase by phase

The screen keeps its structure: carousel on top, the step in the middle, the magic button at the bottom. A new **status line** sits right under the carousel in large text (`--pu-text-large`), so the active person and what they are doing read together. All times are computed from stored timestamps and the clock, never from a running counter, so they are right after the phone was locked.

#### Before the first set of an exercise

- Heading: exercise name; caption "Exercise 2 of 5 · Set 1 of 3"; machine name (or "Free weight" for a step without a machine whose kind is dumbbell or barbell).
- **"Last time: 60 kg × 10, 10, 8 · 12 Dec"** as a caption under the heading: the person's sets of this exercise in the most recent other workout. "First time" when there are none.
- Reps and load are pre-filled with **set 1 of last time** (see Prefill rule). Machine settings as today.
- Status line: "Hold ↑ to start". The legend of the magic button is unchanged.

#### Doing a set

- Status line: **"Set 2 running · 0:42"**, updated every second while the screen is visible.
- Duration exercises: the time is the value; the line is larger and there are no value fields.
- Reps and load stay editable (people often adjust the reps at the end). Down stops and logs.

#### Resting

- After Down the set appears in a short **list of this exercise's sets** under the values: "1 · 60 kg × 10", "2 · 60 kg × 10". The list is a `MenuGroup` of rows; tapping a row opens the fix-a-set `Dialog` (see Undo).
- Status line: **"Rest 1:24"**, counting up from the person's last `stopped_at` in this workout. When the rest target is reached it adds "· Ready" and the line gets the accent color; the word carries the meaning, not the color.
- Values are pre-filled with **the next set of last time** if it exists, else the set just logged.
- When the person reached the target sets, the status line says "3 of 3 done · Hold → for Leg press".
- **Rest target:** a phone setting "Rest reminder" in Settings with Off, 60 s, 90 s (default), 2 min, 3 min. No sound and no notification (see Open questions); on Android a short `navigator.vibrate` when the target is reached while the screen is on, nothing on iOS (ADR 0009 found it unsupported there).

#### Between exercises

- After Right the status line says **"Up next: Leg press"** for the next step, with its machine, and the "Last time" caption. A `Missing` step shows the banner and proposal of [0178](0178-workout-adapts-to-gym.md) as today.
- **"Do another first"**: a plain button under the step opens a `Dialog` listing this person's remaining steps; choosing one sets the person's `cursor` to it. This handles a busy machine without changing the plan order for anybody else. It changes no data.
- **Add an exercise**: the existing "Add a machine" stays; "Other options" gains **"Add from the library"** (the exercises ready here, as "Pick another exercise" lists them in 0178), which appends a step with `Workout::add_step` and the machine resolved for the gym.
- **Free weights:** a step without a machine whose exercise kind is dumbbell, barbell or other can log; the load field steps through `weights::default_weights(None, None, Some(kind))`. Only kind "machine" still asks for a machine.

#### Finishing

- "Finish workout" stays a plain button at the end of the page, and Right stays the held confirmation (ADR 0009).
- The confirm view becomes a **preview**: "52 min · 3 people · 41 sets", and a line per person "Anna: 5 of 6 exercises".
- **Running sets no longer block.** The preview says "Ben's running set will be logged with 12 reps." On confirm, each running set is stopped at the finish time with its shown values; a running set that cannot be stopped (no reps on a reps exercise) is removed. Steps left open stay open; they are neither skipped nor counted as done.
- After the write the app **replaces** the workout with the **Summary** screen (not Home), so system back from the summary does not return into the finished workout.

#### Multi-person turn taking

- The carousel turns after a set as today (`next_active`). With the rest timer in place, the phone setting's third mode "longest rest first" becomes understandable; its label in Settings gains the hint "the one who rested longest".
- Each carousel item gets an optional **caption** under the avatar (a generic `CarouselItem.caption: Option<String>`): "0:42" for a running set, "Rest 1:24", "Done" when the person has no step left. So the person in the middle sees at a glance who is ready next. The caption is text, so it does not rely on color.
- Turning the carousel still needs no hold and changes no data.

#### Undo and fixing a set

- Tapping a logged set row opens a `Dialog` "Set 2 · Leg press" with the reps and load `ValueField`s pre-filled, and the actions **Save**, **Remove set** (danger) and **Cancel**.
- Save calls `update_values` on the stopped set (it is allowed on a stopped set) and saves it; Remove soft-deletes the set. Because `current_step` only counts live sets, removing the only set of a step reopens the step.
- After Down, a `Toast` "Set 2 logged" appears for 2 s with no action; the row is the way to fix it. A toast with an Undo button would be a small target that disappears; the row stays.
- The same `Dialog` is used in the workout detail of the history, so a wrong set can be fixed after the workout too.
- This needs the ADR 0009 amendment **P1** below.

#### Resuming

- Reopening a running workout works today; with the timers the screen now shows "Set running 14:02" or "Rest 3:10" at once.
- **Stale workout:** when the app opens a running workout whose last activity (the newest of `started_at`, every set's `started_at`/`stopped_at`, every participant's `joined_at`/`left_at`) is more than **3 hours** ago, a `Dialog` asks "This workout is still open. Last set at 19:15 yesterday." with **Finish at 19:15** (ends it at the last activity, running sets as in Finishing) and **Keep going**. Finishing it this way opens the Summary.

### Prefill rule

`logging::prefill(person, exercise, set_number, this_workout_sets, earlier_sets, step, measure, list)` in `pumpen-core`, moved out of `Ctx::prefill`:

1. A running set: its values.
2. A set of this person and exercise already stopped in this workout: the values of **last time's set with the next number** if last time had that many sets, else the last set stopped now.
3. Last time (the most recent other workout where the person did a stopped set of this exercise): its set with the same number, else its last set.
4. Nothing: the step's target reps and, for weight, the first value of the list; for level, 1.

A weight that is not on the machine's list stays as it is and shows as off-list (as `off_list_text` does today). No automatic progression ("+2.5 kg"), which the overview keeps out of scope.

To find last time, the workout screen loads the sets of this person and these exercises from all workouts once at start (the same `list()` it does today, filtered differently), not on every set.

### Results

#### Summary after a workout

A new screen `Screen::Summary(workout_id)` with the tap bar: Next "Done" goes to Home; Back is hidden. It is the same view as the workout detail in History, so it is built once.

```text
Push · Tue 15 Dec · Gym B            (PageTitle, overline = date)
┌───────────────┬───────────────┐
│ 52 min        │ 41 sets       │      Stat components
│ duration      │ 3 people      │
└───────────────┴───────────────┘
( Anna | Ben | Cem )                    Choice of person, shown only with > 1 person
  ★ 2 new bests                          headline for this person
  4 250 kg volume · ↑ 6 % vs 8 Dec       Weight exercises only; words + arrow
  6 of 6 exercises · 18 sets · 48 min
  ▸ Exercises (Disclosure, closed)
      Leg press      ★ Best  80 kg × 8   3 sets · 1 920 kg
      Chest press             45 kg × 10  3 sets · 1 350 kg  ↓ 5 kg vs 8 Dec
      Plank                   1:30 longest  3 sets · 4:10
      Bike                    Level 8      1 set · 12:00
```

Per person:

- **Duration:** from the person's first `joined_at` to their last `left_at` (or the workout's end).
- **Exercises:** done (at least one stopped set) of the steps the person saw; skipped ones are counted apart: "5 of 6 exercises, 1 skipped".
- **Sets:** stopped live sets.
- **Measure-appropriate total** per exercise and, for the headline, summed over Weight exercises only:
  - Weight: volume = Σ reps × weight, shown in kg without decimals ("1 920 kg").
  - Level: the highest level and the time of all sets ("Level 8 · 12:00").
  - Duration: the longest set and the time of all sets ("1:30 longest · 4:10").
  - A person with no Weight exercise gets "18 sets · 48 min" as the headline.
- **Personal bests** (see Personal bests), marked with a star glyph and the word "Best", never color alone.
- **Comparison to last time:** the most recent ended workout with the **same plan** in which this person logged at least one set. Per exercise the change of the best set ("↑ 2.5 kg", "↓ 1 rep", "same"), and for the headline the change of volume in percent. Without a plan, or the first time, the comparison is left out, not "0 %".

The step-by-step set list sits under the `Disclosure`; the screen opens with it closed.

#### Personal bests

A set is a best if it beats every earlier stopped live set of **the same person and exercise** (earlier = `stopped_at` before this workout's `started_at`). A person's first workout with an exercise has no bests for it; the summary says "First time" instead.

| Measure | Best kinds | Tie-break |
| --- | --- | --- |
| Weight | Heaviest weight (any reps); best estimated 1RM (Epley, 1 to 10 reps) | Heavier first, then more reps |
| Level | Highest level | More reps, then longer set |
| Duration | Longest set | — |

At most one best per exercise is shown in the summary (the heaviest weight wins over the 1RM if both are new), so the list stays short.

**Estimated one-rep max:** Epley, `e1rm = w × (1 + r / 30)`, computed in integer grams as `w × (30 + r) / 30`, rounded half up. For `r = 1` it is `w`. For `r > 10` it is not computed, because the formulas "greatly diverge after about 10 reps" (Wikipedia). Only for Weight exercises.

#### History

A new Home tile **History** with the detail "Last: Tue · Push" (or "No workouts yet") opens `Screen::History`.

- A `MenuGroup` per month ("December 2026"), newest first; each row: title "Tue 15 Dec · Push" (or "Workout" without a plan), value "52 min", subtitle-like value with the people's initials when more than one person was in it ("A B"). Tap opens `Screen::WorkoutDetail(id)`.
- When the phone has more than one person, a `Choice` on top: "Everyone", then each person; it filters to workouts in which that person logged a set, and the detail then opens with that person selected.
- Only the latest 3 months are rendered; a row "Show older" loads the rest. The running workout is listed first as "Now · Push", and opens the workout.
- **Workout detail:** the summary view above, plus a danger row "Remove workout" (a `Dialog` names the date and the number of sets; soft delete of the workout, its sets and skips). Tapping an exercise row opens a `Dialog` with its sets and "Open exercise" (the exercise hub); tapping a set there opens the fix-a-set `Dialog`.

#### Progress of one exercise

The exercise hub ([0174](0174-exercises-library-and-hub.md)) gets a **Progress** group at its top, so progress is two levels below Home (Exercises → exercise) and no new screen is added.

```text
Leg press                              (PageTitle)
Progress  [Anna ▾]                      MenuGroup header; Choice of person only if >1 did it
  Best 80 kg × 8 · 15 Dec               headline (Stat)
  Est. 1RM 101 kg   ↑ 6 kg in 3 months  second Stat, words + arrow
  [ chart: session best over time ]     LineChart, last 3 months
  ( 3 M | 1 Y | All )  ( Best | 1RM | Volume )   two Choices, shown only with ≥ 2 sessions
  ▸ All 14 sessions (Disclosure)        rows "15 Dec · 80 kg × 8, 8, 6"
Details / Trains / Types / On machines  (as today)
```

- **One point per workout** (session): the session's value of the chosen metric.
- **Metrics by measure:** Weight: "Best" (heaviest weight of the session; the label shows reps), "1RM" (best estimated 1RM of the session), "Volume" (session volume). Level: "Level" (highest), "Reps" (total). Duration: "Longest", "Total". The first metric is the default.
- **Ranges:** 3 months (default), 1 year, All.
- The best point of the range is drawn as a larger point with a ring and labelled "Best"; the newest point is labelled with its value.
- Person: the active person by default; the `Choice` only lists people with a stopped set of this exercise.

#### Per person

- The summary and the workout detail have a `Choice` of the people in the workout (hidden with one person); each person's numbers are their own.
- History filters by person; the exercise progress shows one person at a time.
- Once [0190](0190-people-management.md) is merged, the person page can get a row "Workouts · 23" that opens History filtered to that person. That row is left to a later task (open question 6), so this design does not touch 0190's files.

#### Empty states

| Where | Text | Action |
| --- | --- | --- |
| History, no workout | "No workouts yet. Finished workouts show up here." | "Start workout" |
| History filtered to a person with none | "Anna has no workouts yet." | — |
| Exercise hub, no stopped set | Progress group shows "No sets yet. Your progress shows here after the first workout." | — |
| Exercise hub, one session | Headline only ("Best 60 kg × 10 · 12 Dec"), no chart, no Choices | — |
| Summary, a person with no set | "No sets logged." for that person | — |

### Data and pure functions in `pumpen-core`

New module `stats.rs`, pure and unit-tested, no I/O. The web side loads records and calls these.

| Function | Input | Output |
| --- | --- | --- |
| `e1rm(weight: Grams, reps: u32) -> Option<Grams>` | one set | Epley for 1 to 10 reps, else `None` |
| `set_volume(set) -> u64` | a stopped Weight set | reps × grams (gram-reps; kg = ÷ 1000) |
| `exercise_total(measure, sets) -> Total` | the stopped sets of one exercise | `Total::Volume(u64)`, `Total::Level { max: Level, time_ms: i64 }`, `Total::Time { longest_ms, total_ms }` |
| `summarize(workout, sets, skips, exercises) -> Vec<PersonSummary>` | one workout's records | per person: `duration_ms`, `exercises_done`, `exercises_seen`, `skipped`, `sets`, `volume: Option<u64>`, `per_exercise: Vec<ExerciseLine>` |
| `bests(person, exercise, measure, this_workout_sets, earlier_sets) -> Vec<Best>` | | `Best { kind: BestKind, set: RecordId }`; empty for a first time |
| `previous_workout(workout, person, workouts, sets) -> Option<&Workout>` | | last ended workout with the same plan where the person logged a set |
| `compare(this: &PersonSummary, previous: &PersonSummary) -> Comparison` | | per exercise `Change::{Up(i64), Down(i64), Same}` of the best set and the volume percent |
| `session_points(person, exercise, metric, sets, since) -> Vec<Point>` | all sets of the person and exercise | one `Point { at: Timestamp, workout: RecordId, value: i64, best: bool }` per workout, oldest first |
| `thin(points, max) -> Vec<Point>` | points | at most `max` points: when there are more, one per ISO week (the week's best), then one per month; the overall best is always kept |
| `history_rows(workouts, sets, filter_person) -> Vec<HistoryRow>` | | ended workouts newest first with duration, people, set count |

In `logging.rs` and `workout.rs` (core):

| Function | Purpose |
| --- | --- |
| `logging::last_time(person, exercise, before, sets) -> Vec<&Set>` | the stopped sets of the most recent other workout, in order |
| `logging::prefill(...)` | the Prefill rule above |
| `logging::rest_ms(sets, workout, person, now) -> Option<i64>` | time since the person's last stopped set in this workout; `None` while a set runs or before the first |
| `logging::elapsed_ms(set, now) -> i64` | running time of a set, never negative |
| `logging::remove_set(set, clock)` | soft delete of a stopped or running set |
| `logging::edit_stopped(set, measure, reps, load, clock)` | `update_values` for a stopped set, same rules as `stop_set` (reps ≥ 1 unless Duration) |
| `Workout::last_activity(&self, sets) -> Timestamp` | the newest timestamp of the workout, its participants and its sets |
| `Workout::end_at(&mut self, at, clock)` | like `end`, at a given time not before `started_at`; `end` calls it with now |
| `logging::finish_running(sets, measures, at, clock) -> (Vec<Set>, Vec<Set>)` | the running sets to stop (with their values) and those to remove |
| `AppSettings.rest_reminder: RestReminder` and `logging::rest_ready(rest_ms, reminder)` | the phone setting Off, 60, 90 (default), 120, 180 s and whether the rest reached it |

All numbers are integers (`Grams`, ms), as ADR 0005 asks; percent changes are rounded to whole percent.

### Chart and stat components in `pumpen-ui`

New module `chart.rs` (generic, no domain words, ADR 0010):

- **`LineChart`**: props `points: Signal<Vec<ChartPoint>>` with `ChartPoint { x: f64, y: f64, label: String, emphasis: bool }`, `x_labels: (String, String)` (first and last), `y_format` as precomputed `y_min_label` and `y_max_label` strings, `summary: String` (the text alternative), `height: u32` (default 180).
  - Inline SVG with `viewBox="0 0 358 180"` and `width: 100%`, so it fits the 390 px screen minus the page padding and scales with the UI scale setting.
  - A polyline in `--pu-accent`, points as circles; an `emphasis` point is larger with a ring and its `label` as text beside it, so it is not marked by color alone. Grid lines and labels in `--pu-border` and `--pu-muted`; dark mode follows the tokens.
  - The `svg` has `role="img"` and `aria-label` = `summary` (for example "Leg press, best set per workout, 14 workouts from 60 kg to 80 kg, best 80 kg on 15 Dec"); points are `aria-hidden`.
  - One point draws a dot and no line; zero points draw nothing (the screen shows the empty state).
  - The y range is padded 10 % and starts at the minimum, not 0, so small changes are visible; the two y labels say what the range is.
- **`Stat`**: a large value, a small label, an optional change text with a `Trend::{Up, Down, Flat}` that adds "↑", "↓" or "→" before the text. Down is muted, not red (principle 4).
- **`Segmented`** is not needed: `Choice` already exists.

No JavaScript chart library and no new dependency: a polyline of at most 60 points is a few lines of Rust and costs nothing to load.

### Staying fast with a big history

- **Size:** three people, four workouts a week, 25 sets each give about 15 000 sets a year; one set is about 300 bytes of JSON, so about 4.5 MB a year.
- **Load once per screen:** History, the summary and the exercise hub each call `list()` on sets once and compute in Rust. Workout and summary only keep the sets they need after filtering.
- **Draw little:** a chart shows at most 60 points (`thin`), the history list renders 3 months and pages on.
- **Measure before optimizing:** task 0202 measures the load of History on the owner's phone with a generated year of data. If it takes more than 300 ms, a follow-up task adds IndexedDB indexes on `sets.workout`, `sets.exercise` and `sets.person` (a store version change, no format change). A cached summary on the workout record is not added now; it would need a format change and could go stale when a set is fixed.

### Navigation

```text
Home
├── Start workout (hero) → Start workout → Workout → Summary (replaces Workout) → Done → Home
├── History  "Last: Tue · Push"    NEW wide tile under the hero
│   └── History list (by month, filter by person)          Next: none
│       └── Workout detail = summary view + Remove workout  Next: none
│           └── exercise name → Exercise hub (cross-link, existing screen)
├── Plans · Exercises · Machines · Gyms   (2 × 2 as today)
│   Exercises → Exercise hub: NEW Progress group on top (chart in place, sessions in a Disclosure)
└── Settings → Workout: "Rest reminder  90 s"  NEW row (Dialog with Choice)
```

- Home: the hero Start workout, then a wide History tile, then the 2 × 2 grid of Plans, Exercises, Machines and Gyms as today. History is wide because it is opened often and is not a management list; the grid keeps the four peers of 0170.
- Every results screen is at most two levels below Home (History → detail; Exercises → hub). Cross-links open existing screens.
- Summary and workout detail use the tap bar (ADR 0012); only the running workout has the magic button.

### Avoid overwhelm

1. The summary opens with two numbers and one line per person; the set list is closed.
2. The exercise hub shows one headline, one chart, and the Choices only once there are two sessions.
3. History shows dates and durations, not numbers per set; numbers are in the detail.
4. No new required setting: the rest reminder has a default, the stale check needs no setup.
5. Words, not jargon: "Best", "Last time", "Rest", "Est. 1RM" is the only abbreviation, and its row has the caption "estimated one-rep max".

### ADR changes proposed

Explicit proposals; nothing changes until the owner accepts them.

- **P1 (accepted by the owner, 2026-12-17) – Fix a logged set with a tap and a `Dialog` in the workout (amends ADR 0009).** ADR 0009 says every move that changes data goes through the magic button or the carousel with the hold. Editing or removing a logged set from the set list is a tap that opens a `Dialog`; Save or Remove in the `Dialog` is the second, deliberate step, as ADR 0012 decided outside the workout. The magic button's four moves do not change. Task 0200 adds this amendment to ADR 0009 and needs the owner's yes.
- **P2 – Log a set with Down alone (optional, not in a task).** Each set costs two holds (Up and Down). Down without a running set could log a finished set with the shown values and `started_at = stopped_at`, halving the holds (ADR 0009's own example: 46 holds, about 1.5 minutes). The set's duration is then unknown, and the rest still works. Recommended default: **not now**; first see how the rest timer and prefill change the feel. If the owner wants it, it is a small follow-up in `logging.rs` and `workout.rs` plus an ADR 0009 amendment.
- The tint removal is [0191](0191-workout-without-background-color.md)'s amendment, not part of this design.

## Tasks

Issue numbers are given when the owner creates the issues; the lead renumbers the files then.

| # | Title | Scope | Depends on | Files touched | Model | Acceptance summary |
| --- | --- | --- | --- | --- | --- | --- |
| [0195](0195-core-workout-summary-and-bests.md) | Core: workout summary, totals and personal bests | `stats.rs`: `e1rm`, volume, totals, `summarize`, `bests`, `previous_workout`, `compare`, `history_rows` | — | `pumpen-core/src/{stats.rs (new), lib.rs}` | Sonnet | Epley values, totals per measure, first time has no bests, ties, same-plan comparison, deleted sets ignored |
| [0196](0196-core-exercise-progress-series.md) | Core: progress series of one exercise | `session_points`, metrics per measure, ranges, `thin` | 0195 (chain S) | `pumpen-core/src/stats.rs` | Sonnet | one point per workout, best flag, thinning keeps the best, at most 60 points |
| [0197](0197-core-last-time-rest-and-finish.md) | Core: last time, prefill, rest, fixing sets and finishing | `last_time`, `prefill`, `rest_ms`, `elapsed_ms`, `RestReminder` setting, `edit_stopped`, `remove_set`, `last_activity`, `end_at`, `finish_running` | — | `pumpen-core/src/{logging.rs, workout.rs}` | Sonnet | prefill order, rest after stop, `AppSettings.rest_reminder` defaults to 90 s, end at a past time, running sets stopped or removed |
| [0198](0198-ui-line-chart-and-stat.md) | UI: line chart and stat | `LineChart`, `ChartPoint`, `Stat`, `Trend`; carousel caption | — | `pumpen-ui/src/{chart.rs (new), carousel.rs, lib.rs, style.rs}` | Sonnet | SVG only, text alternative, emphasis not by color, no domain words, dark mode tokens, 390 px |
| [0199](0199-workout-last-time-and-timers.md) | Workout: last time, status line, timers and free weights | prefill from earlier workouts, "Last time" caption, status line, rest reminder setting, carousel captions, free-weight steps, "Do another first" | 0197, 0198, #190, #191 | `pumpen-web/src/screens/{workout.rs, settings.rs}` | Sonnet | first set pre-filled from last time, timers right after unlock, rest Ready text, dumbbell step logs without machine |
| [0200](0200-workout-fix-a-set-and-finish.md) | Workout: fix a set, finish with running sets, stale workout | set list rows with the fix `Dialog`, finish preview, running sets stopped, stale `Dialog`, ADR 0009 amendment P1 | 0199 (chain W) | `pumpen-web/src/screens/workout.rs`, `docs/adr/0009-…md` | Sonnet | edit and remove a set, finish not blocked, "Finish at 19:15" |
| [0201](0201-workout-summary-screen.md) | Summary after a workout | `Screen::Summary`, shared summary view, finish opens it | 0195, 0198, 0200 (chain W) | `pumpen-web/src/{nav.rs, app.rs, screens/mod.rs, screens/summary.rs (new), screens/workout.rs}` | Sonnet | per person numbers, bests with star and word, comparison, Disclosure closed, Done → Home, back does not reopen the workout |
| [0202](0202-history-list-and-detail.md) | History list and workout detail | Home tile, list by month, filter by person, detail with remove and fix | 0201 (chain W) | `pumpen-web/src/{nav.rs, app.rs, screens/mod.rs, screens/home.rs, screens/history.rs (new), screens/summary.rs, screens/workout.rs}` | Sonnet | tile detail, month groups, 3 months then "Show older", filter, remove with `Dialog`, load time measured |
| [0203](0203-exercise-progress-on-hub.md) | Exercise hub: progress | Progress group, headline, chart, Choices, sessions Disclosure | 0196, 0198 | `pumpen-web/src/screens/exercise.rs` | Sonnet | headline, chart with text alternative, Choices only with 2 sessions, person Choice, empty state |

Order for one worker per chain:

- **S:** 0195 → 0196 (same file `stats.rs`).
- **L:** 0197, beside S (it touches `logging.rs` and `workout.rs` only, no `lib.rs`).
- **U:** 0198, beside S and L.
- **W:** 0199 → 0200 → 0201 → 0202 (all touch `workout.rs` or the screen registry `nav.rs`/`app.rs`/`mod.rs`). 0199 starts after 0197, 0198, [#191](0191-workout-without-background-color.md) (also edits `workout.rs`) and [#190](0190-people-management.md) (also edits `settings.rs`). 0201 also needs 0195.
- **0203** after 0196 and 0198; it touches only `screens/exercise.rs`, so it runs beside chain W.

## Open questions

Each has the default this design uses.

1. **Rest timer: count up or count down?** Default: count up, with "Ready" at the target. Counting up is right even without a target and after the phone was locked.
2. **A sound or notification when rest is over?** Default: no. A web app cannot reliably run a timer in the background on iOS; a visual "Ready" plus Android vibration while the screen is on is honest. Revisit if the owner misses it.
3. **Rest target per exercise?** Default: one phone-wide value (90 s). Per exercise later, if needed.
4. **Stale workout threshold?** Default: 3 hours since the last activity.
5. **Estimated 1RM formula?** Default: Epley, 1 to 10 reps only.
6. **Person page row "Workouts" ([0190](0190-people-management.md))?** Default: a small follow-up task after 0190 and 0202 are merged; not in this set, to avoid touching 0190's files.
7. **What is "last time" for prefill: the last workout with this exercise, or the last workout with the same plan?** Default: the last workout with this exercise, at any gym. A different machine at another gym can have another weight list; an off-list weight is kept and shown as such.
8. **Comparison basis on the summary?** Default: the last workout of the same plan with this person; none without a plan.
9. **Log with Down alone (P2)?** Default: not now.
10. **Edit a set's times?** Default: no; only reps and load can be fixed.
11. **Count a removed workout's sets in bests?** Default: no; removed (soft-deleted) workouts and sets are ignored everywhere.
12. **Volume unit in pounds?** Default: kg only, as the rest of the app today.

## Out of scope

- Body metrics (bodyweight, measurements); they are in the overview's scope but get their own design.
- Muscle group charts ("which body parts you trained this week"), weekly totals, calendars, streaks.
- Automatic progression or suggestions ("try 62.5 kg"), which the overview excludes.
- Sharing a summary as an image; sending workouts to another phone (ADR 0006).
- Apple Health, Google Fit or watch integration.
- Creating the issues; the owner decides.

## Deviations

none
