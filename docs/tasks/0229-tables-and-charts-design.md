# 0229 – Tables and charts: the end of a workout, weeks and months (design)

| Field | Value |
| --- | --- |
| Issue | — (design, no code) |
| Related | [0247 design](0247-past-workouts-and-results-design.md) (reviews this design after market research: a tap on a bar selects its period; tasks 0248 to 0252 add more), [0193 design](0193-workout-flow-and-results-design.md), [0201](0201-workout-summary-screen.md), [0202](0202-history-list-and-detail.md), [0203](0203-exercise-progress-on-hub.md), [0198](0198-ui-line-chart-and-stat.md), [0140](0140-navigation-redesign.md), [0171](0171-core-muscle-groups-and-exercise-attributes.md), [0221](0221-backup-reminder-and-font-sizes.md), [0222](0222-scroll-hint-and-full-screen.md), [#218](https://github.com/dnegi-dev/pumpen/issues/218), [#227](https://github.com/dnegi-dev/pumpen/issues/227), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner asked for "a few tables and charts for the end of every workout, and to see days, weeks and months". After this design is built he sees, at the end of a workout, what he trained today and where the workout sits in his week; and from History he opens one calm page that answers "how was this week (or month), and how does it compare to the weeks before". Nothing is added to Home. This task is the design only; tasks 0231 to 0237 implement it.

## What exists

Read from the code at `5c695e9`. [0193](0193-workout-flow-and-results-design.md) settled the results of one workout and of one exercise; this design does not change them.

| Where | What it shows today | Code |
| --- | --- | --- |
| Summary after a workout and workout detail ([0201](0201-workout-summary-screen.md), [0202](0202-history-list-and-detail.md)) | `PageTitle`; two `Stat`s (duration, sets with "N people"); a `Choice` of people; per person a headline ("★ 2 new bests"), the volume line with the change against the last workout of the same plan, a facts line; a closed `Disclosure` "Exercises" with one `MenuGroup` per exercise (best set, total, change) | `screens/summary.rs`, `stats::{summarize, bests, previous_workout, compare}` |
| History ([0202](0202-history-list-and-detail.md)) | Finished workouts by month, filter by person, "Show older" after 3 months | `screens/history.rs`, `stats::history_rows` |
| Exercise hub, Progress ([0203](0203-exercise-progress-on-hub.md)) | Best set, est. 1RM, a `LineChart` of one exercise over 3 M / 1 Y / All, all sessions | `screens/exercise.rs`, `stats::{session_points, thin, headline}` |
| Components | `LineChart`, `ChartPoint`, `Stat`, `Trend` (chart.rs); `MenuGroup`, `MenuRow`, `Disclosure` (menu.rs); `Choice` (input.rs); `EmptyState`, `Section` (card.rs) | `pumpen-ui/src` |
| Data | `Exercise.muscles` (keys, the first is the primary one; built-in key `cardio`), `Set.started_at`/`stopped_at`, `Workout.participants` | `pumpen-core` |

**Gaps against the ask.** Nothing groups workouts by day, week or month; nothing counts what a person trained per muscle group; cardio time is only visible per exercise; bests are only visible per workout or per exercise, never "what improved this month". 0193 explicitly left "muscle group charts, weekly totals, calendars, streaks" out of scope; this design takes up the first three and keeps streaks out. There is no table component and no bar chart.

Every number this design needs can be computed from the stored records. **No new record, no new setting and no format change.**

## Principles

0193's principles hold: one headline, details on demand; calm, no streaks, scores or red; words and marks, never color alone. Added here:

1. **One question per view.** Each table or chart below names the question it answers. A view that answers no question a person asks in the gym or on the sofa is not built.
2. **Counts before kilograms.** Sets and workouts mean the same for every exercise; volume in kg only exists for weight exercises and mixes machines. Counts lead, kg is an option.
3. **Text survives scaling.** All labels are HTML text, not SVG text, so they wrap at 200 % UI scale ([0221](0221-backup-reminder-and-font-sizes.md)) instead of overlapping. SVG draws marks only.
4. **Unfinished periods are not judged.** The current week or month shows no change arrow; a half week compared with a full one would always read as "down".

## Design

### Where things live

```text
Home                                         unchanged: no new tile, no new row
├── Start workout → … → Summary  (A) muscles, this week, sets vs last time
└── History
    ├── NEW row "Trends"  value "3 this week"  (above the month groups)
    │   └── Trends  (B) Week | Month, one period at a time, ‹ › to step back
    │       └── a day in the calendar → Workout detail (existing)
    │       └── a best in the bests table → Workout detail (existing)
    └── month groups → Workout detail (existing, gets A too)
```

- **Home stays as it is.** The History tile is the door to everything about the past. A seventh entry on Home for something looked at once a week would be the overload the owner dislikes.
- **Trends is one level below History**, so two taps from Home and within the "at most three levels" rule of [0140](0140-navigation-redesign.md). It is a plain screen with the tap bar ([ADR 0012](../adr/0012-tap-bar-outside-the-workout.md)): Back, no Next. It deletes nothing, so it needs no `Dialog`.
- **The "day" view is the existing workout detail.** A day almost always has one workout; its summary already is the day. A tap on a marked day in the Trends calendar opens it (a `Dialog` lists the workouts when a day has more than one).

### (A) The end of each workout

The Summary and the workout detail share one view ([0201](0201-workout-summary-screen.md)), so everything here shows in both. Per chosen person, after the facts line and before the "Exercises" `Disclosure`:

```text
Push · Tue 15 Dec · Gym B                       PageTitle
52 min          18 sets                          Stat Stat (as today)
duration        2 people
( Anna | Ben )                                   Choice (as today)
★ 2 new bests                                    headline (as today)
4 250 kg volume · ↑ 6 % vs 8 Dec                 (as today)
6 of 6 exercises · 18 sets · 48 min              (as today)
                                                 ── NEW from here ──
Trained today                                    Text, caption style
Chest      ██████████████████████  8 sets        BarList, at most 5 rows
Shoulders  ███████████             4 sets
Triceps    ████████████████        6 sets
Cardio 12 min                                    Text, only with cardio sets
This week                                        Text, caption style
 M   T   W   T   F   S   S                       CalendarGrid, 1 row, not tappable
 ·  (●) ·   ●   ·   ·   ·                        ● trained, ( ) this workout's day
Workout 2 this week · 1 h 40 min                 Text
▸ Exercises                                      Disclosure (closed, as today)
    Leg press                                    MenuGroup header (as today)
      ★ Best 80 kg × 8           1 920 kg        MenuRow (as today)
      ↑ 2.5 kg vs 8 Dec                          MenuRow (as today)
      Set  Today         8 Dec                   NEW Table inside the group
      1    80 kg × 8     77.5 kg × 8
      2    80 kg × 8     77.5 kg × 8
      3 ★  80 kg × 8     77.5 kg × 6
```

**A1 – Trained today (muscle split of the workout).** Question: "What did I hit today?" Marks: one horizontal bar per muscle group with its name and the count as text ("8 sets"). A set counts once, for the **primary muscle** of its exercise (the first key of `Exercise.muscles`). Sorted by sets, most first; ties in the built-in order. At most **5 rows** (assumption); the rest are summed into "Other". Exercises without muscles count as "Not set". Sets of exercises whose primary muscle is `cardio` are left out here and go to A2. Shown only when the person trained **two or more groups**; one bar says nothing the exercise list does not. Component: `BarList` (new, A in the components table).

**A2 – Cardio time.** Question: "How long was I on the bike?" Marks: one line "Cardio 12 min", the summed set time (`stopped_at − started_at`) of the person's sets whose exercise has `cardio` among its muscles (assumption; with [#227](https://github.com/dnegi-dev/pumpen/issues/227) cardio exercises are time-only by default, so their sets carry exactly this time). Hidden without such sets. Component: `Text`.

**A3 – This week.** Question: "Am I on track this week?" Marks: a 7-day strip of the week the workout started in, Monday first (assumption: weeks start on Monday, the ISO and German convention); a filled circle and the text "trained" in the cell's label for each day with a workout of this person; the workout's own day has a ring. Under it: "Workout 2 this week · 1 h 40 min", the position of this workout among the person's workouts of that week and their summed time. In the workout detail of an older workout it says "Workout 2 of 4 that week". Component: `CalendarGrid` (new) with one row, cells not tappable here; `Text`.

**A4 – Sets compared with last time (table).** Question: "Did I do better than last time, set by set?" 0201 shows only the best set and its change; at home the owner wants every set. Marks: inside each exercise group of the closed "Exercises" `Disclosure`, a `Table` with the columns "Set", "Today" and the date of the compared workout ("8 Dec"). The compared workout is the one `previous_workout` picked for the change row, so the table and the change row never disagree; without one (no plan), the most recent other workout with this exercise (`logging::last_time`). The best set of today has "★" before its number. Rows: as many as the longer of the two sides; a missing side shows "–". First time: a two-column table ("Set", "Today") and the caption "First time". Values as `set_text` writes them today ("80 kg × 8", "Level 8 × 12", "1:30"). Component: `Table` (new).

Why A1 to A3 are open and A4 is closed: A1 and A3 are a few short lines that answer the two questions people ask right after training; A4 is long and is for review, so it stays behind the existing `Disclosure`.

### (B) Trends: weeks and months

`Screen::Trends`, opened from the History row "Trends". The value of the row is the number of workouts this week of the person History is filtered to, or of everyone ("3 this week", "None this week"). Hidden while History is empty.

```text
‹ Back                                           BottomBar: Back only
Trends                                           PageTitle, overline: person name
( Anna | Ben )                                   Choice, only with > 1 person
( Week | Month )                                 Choice, default Week
 ‹        14 – 20 Dec 2026         ›             StepNav; › disabled at the current one
 M    T    W    T    F    S    S                 CalendarGrid: 1 row (week) or 5–6 (month)
 14  (15)● 16   17●  18   19   20                ● trained; ( ) today; tap a ● → detail
3 workouts            2 h 36 min                 Stat Stat; change only for past periods
↑ 1 vs week before    ↓ 12 min
Cardio 1 h 20 min                                Text, only with cardio
Muscles                                          Text, caption style
Chest       ██████████████████  9 sets           BarList, every group with sets
Back        ████████████        6 sets
Quads       ██████████          5 sets
…
Not trained: Calves, Hamstrings                  Text, only for a past period (rule below)
Last 12 weeks                                    Text, caption style
 ▁ ▃ ▅ ▃ ▆ ▅ ▃ ▇ ▅ ▅ ▆ ▒                          BarChart; selected bar marked ▲, current dashed
 15 Sep                      14 Dec               x labels (HTML)
( Workouts | Time | Volume )                     Choice; Volume only with weight sets
▸ New bests (2)                                  Disclosure, closed; hidden without bests
    Date     Exercise     Best                   Table; a row opens the workout detail
    15 Dec   Leg press    ★ 80 kg × 8
    17 Dec   Chest press  ★ 47.5 kg × 6
```

Everything on the page is for **one person** (the one History is filtered to, else the active person, else the first). Totals of "everyone" mix bodies and are not a question anyone asks.

**B1 – Period and calendar.** Question: "When did I train?" A `StepNav` steps through weeks or months, back to the period of the person's first workout; forward stops at the current one. The `CalendarGrid` shows the period's days, Monday first: a filled circle plus a bold day number for a day with a workout, a ring for today, muted numbers for days outside the month or in the future. Cells are at least 44 px high and are buttons only on marked days. Binary marks, no intensity shades (see Not built).

**B2 – Headline numbers.** Question: "How much did I do?" Two `Stat`s: workouts ("3 workouts") and training time ("2 h 36 min", the summed duration of the person's part of each workout as `summarize` computes it). For a finished period each `Stat` gets a change against the period before ("↑ 1 vs week before", "↓ 12 min"); for the current period none (principle 4). A third line "Cardio 1 h 20 min" (A2's rule) when there is cardio.

**B3 – Muscles.** Question: "What did I train this week, and what did I leave out?" `BarList` as A1, but with every group that has sets (built-in groups and own groups, named by `muscle::muscle_name`), cardio excluded. For a **finished** period only, a line "Not trained: Calves, Hamstrings": groups with no set in this period that the person trained in at least one of the **4 periods before** (assumption). Groups the person never trains are not listed, so the line does not nag. Muted text, no warning color.

**B4 – Last 12 periods.** Question: "Am I more or less consistent than in autumn?" A `BarChart` of the 12 periods (assumption) ending with the selected one: workouts per period by default; `Choice` "Workouts | Time | Volume" (Volume only if the person has weight sets; kg as `volume_text`). The selected period's bar is full color with a ▲ mark under it; the others are lighter; the current, unfinished period is drawn with a dashed outline. A caption above the chart says the selected value in words ("This week: 3 workouts"); the x labels under it are the first and last period ("15 Sep", "14 Dec"). Periods without workouts draw a thin base line, so a zero reads as zero and not as missing.

**B5 – New bests.** Question: "What improved this month?" A closed `Disclosure` "New bests (2)" with a `Table`: date, exercise, the best set with "★". One row per exercise and workout, by the rule of the summary (the heaviest weight wins over the est. 1RM; level; longest set). A row opens the workout detail. Hidden when there is none. A chart of bests over time is not built: bests of different exercises share no unit.

**Empty and one-session states.**

| State | What shows |
| --- | --- |
| History empty | No "Trends" row (History shows its empty state as today) |
| Period without a workout | Calendar without marks, "0 workouts", Text "No workouts this week." instead of B3; B4 still shows the other periods; no B5 |
| The person's first week with one workout | One mark, "1 workout", B3 with that workout's groups, no change arrows, B4 with one bar and 11 base lines, no "Not trained" line (no earlier periods) |
| Loading | Title, Choices and StepNav at once; the rest shows "Loading…" until the sets are read |

**Speed.** Trends reads workouts, sets, exercises, own muscle groups and people once ([#218](https://github.com/dnegi-dev/pumpen/issues/218) measured about 0.5 to 0.9 s for a year of sets in desktop Chromium), then computes everything in Rust; stepping between periods computes from memory and does not read again. If #218 adds indexes, Trends benefits without change. A cached weekly total is not stored: it would be a format change and could go stale when a set is fixed.

### Reading without color, dark mode and 200 %

| View | Without color | Dark mode | 200 % UI scale |
| --- | --- | --- | --- |
| `BarList` | the count is text next to each bar; the bar is redundant | bar `--pu-accent`, track `--pu-border` | label and count on one line, the bar on its own line below |
| `BarChart` | selected bar has a ▲ mark and the caption names its value; current bar dashed; text alternative on the svg | tokens as `LineChart` | the svg scales with the width; all labels are HTML and wrap |
| `CalendarGrid` | marked = filled circle and bold number; today = ring; each cell has an `aria-label` ("Tue 15 Dec, trained") | tokens | 7 columns keep the width, numbers grow; at least 44 px high |
| `Table` | ★ and words; numbers right-aligned, tabular | tokens | below about 22 em of container width each row reflows: first cell on its own line, the others as "Today 80 kg × 8" with the column name in front |
| `Stat` | arrows ↑ ↓ → and words (as today) | as today | as today |

## Components in `pumpen-ui`

All generic, no domain words ([ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)); colors from the layout tokens; tested natively where there is logic (layout, reflow class, labels).

| Component | Props | Module | Task |
| --- | --- | --- | --- |
| `BarList` | `items: Signal<Vec<BarItem>>` with `BarItem { label, value: f64, value_label }`; `summary: String` (text alternative) | `chart.rs` | 0233 |
| `BarChart` | `bars: Signal<Vec<Bar>>` with `Bar { value: f64, selected: bool, partial: bool }`; `caption: Signal<String>`; `x_labels: Signal<(String, String)>`; `summary: Signal<String>`; `height: u32` (default 120) | `chart.rs` | 0233 |
| `CalendarGrid` | `header: Vec<String>` (7 weekday letters); `cells: Signal<Vec<CalendarCell>>` with `CalendarCell { text, marked, ring, muted, label (aria), on_press: Option<Callback<()>> }` | `display.rs` (new) | 0234 |
| `Table` | `columns: Vec<TableColumn>` with `TableColumn { title, numeric: bool }`; `rows: Signal<Vec<Vec<String>>>`; `caption: Option<String>`; `on_row: Option<Callback<usize>>` (the first cell becomes a button) | `display.rs` | 0234 |
| `StepNav` | `label: Signal<String>`; `on_prev`, `on_next: Callback<()>`; `can_prev`, `can_next: Signal<bool>` (buttons at least 44 px, disabled when false) | `display.rs` | 0234 |

## Pure functions in `pumpen-core`

New module `trends.rs` (task 0231) and one function in `stats.rs` (task 0232). Integer arithmetic (ADR 0005), no I/O, no browser.

**Local days.** The core works in UTC; weeks and months must follow the phone's clock. The web side passes a function `day_of: &dyn Fn(Timestamp) -> Day`, built from `js_sys::Date` (the local date of each timestamp, so daylight saving is right). Tests pass a UTC function and one with an offset.

| Function or type | Purpose |
| --- | --- |
| `Day(i32)` | a local calendar day as days since 1970-01-01; `from_ymd`, `ymd`, `weekday` (Monday = 0) |
| `PeriodKind::{Week, Month}`, `Period { kind, first: Day }` | `Period::of(kind, day)`, `days()`, `last()`, `prev()`, `next()`, `contains(day)`; a week starts on Monday |
| `WorkoutFacts { workout, day, duration_ms, sets, volume: Option<u64>, cardio_ms }` | `workout_facts(person, workouts, sets, exercises, day_of)`: live ended workouts in which the person has a live stopped set; duration as `stats::summarize`; cardio = set time of exercises with `cardio` among their muscles |
| `PeriodTotal { workouts, duration_ms, sets, volume: Option<u64>, cardio_ms }` | `totals(facts, period)` |
| `trained_days(facts, period) -> Vec<(Day, Vec<RecordId>)>` | the days of the period with workouts, for the calendar |
| `periods_back(period, n) -> Vec<Period>` | the `n` periods ending with `period`, oldest first, for the bar chart |
| `position_in_period(facts, workout, period) -> Option<(usize, usize)>` | "Workout 2 of 4 that week" |
| `muscle_split(sets: &[&Set], exercises) -> Split` | `Split { groups: Vec<(String, u32)>, not_set: u32, cardio_ms: i64 }`: sets per primary muscle key, most first, cardio left out and summed as time |
| `not_trained(person, sets, exercises, period, day_of, lookback: usize) -> Vec<String>` | keys with no set in the period and at least one in the `lookback` periods before |
| `stats::best_events(person, workouts, sets, exercises) -> Vec<BestEvent>` | `BestEvent { workout, at, exercise, kind, set }`, one per workout and exercise, the same sets `bests` finds (summary priority); one pass, oldest first |

`change` for the `Stat`s reuses `stats::Change`.

## Not built, and why

| Idea | Why not | Counterpoint |
| --- | --- | --- |
| Streak counter ("12 days in a row"), weekly goals, rings | 0193 principle 4 (calm); a rest day would "break" it; goals are a setting to manage | A weekly target gives a purpose. If the owner asks, a "goal: 3 per week" line in B2 is small; not now |
| Intensity shades in the calendar (by minutes or volume) | color-only meaning, and a "pale" day reads as a bad day | GitHub-style shades are familiar. The binary mark plus B4 already show the amount |
| Body map (a figure with colored muscles) | needs drawings, means color only, cannot list own muscle groups | It is the most "fun" view. B3 says the same in text |
| Pie or donut chart of muscles | angles are hard to compare; needs a color legend | — |
| Volume in kg per muscle group | mixes machines and free weights; sets per group is the usual measure for training volume | Close call for people chasing strength. Volume stays available in B4 and per exercise |
| Average rest time on the summary | rest differs per exercise by design; one average says little | It is a cheap number from `rest_ms`. Revisit if the rest reminder turns out wrong |
| A year view or annual review | B4 in Month mode shows 12 months; the exercise hub has "All" | — |
| Charts on Home, a seventh Home entry | Home stays a door, not a dashboard ([0140](0140-navigation-redesign.md)) | A tile detail "3 this week" would be one line. Not now; the History row has it |
| Comparing people in one chart, everyone's totals | different bodies; nobody asks it | — |
| Calories | no data to estimate them honestly | — |
| Sharing charts as images | out of scope as in 0193 | — |

## Tasks

Issue numbers are given when the owner creates the issues; the lead renumbers the files then.

| # | Title | Depends on | Files touched | Model |
| --- | --- | --- | --- | --- |
| [0231](0231-core-trends-periods-and-totals.md) | Core: local days, weeks, months and their totals | — | `pumpen-core/src/{trends.rs (new), lib.rs}` | Sonnet |
| [0232](0232-core-best-events.md) | Core: every new best over time | — | `pumpen-core/src/stats.rs` | Sonnet |
| [0233](0233-ui-bar-list-and-bar-chart.md) | UI: bar list and bar chart | — | `pumpen-ui/src/chart.rs` | Sonnet |
| [0234](0234-ui-calendar-grid-table-and-step-nav.md) | UI: calendar grid, table and step navigation | — | `pumpen-ui/src/{display.rs (new), lib.rs, style.rs}` | Sonnet |
| [0235](0235-summary-muscles-week-and-set-table.md) | Summary: trained today, this week, sets vs last time | 0231, 0233, 0234 | `pumpen-web/src/screens/summary.rs` | Sonnet |
| [0236](0236-trends-screen-calendar-and-totals.md) | Trends screen: periods, calendar, totals and bars | 0231, 0233, 0234 | `pumpen-web/src/{nav.rs, app.rs, screens/mod.rs, screens/trends.rs (new), screens/history.rs}` | Sonnet |
| [0237](0237-trends-muscles-cardio-and-bests.md) | Trends: muscles, cardio and new bests | 0236, 0232 | `pumpen-web/src/screens/trends.rs` | Sonnet |

Order:

- **Wave 1, in parallel:** 0231, 0232, 0233, 0234 (no shared file).
- **Wave 2, in parallel:** 0235 and 0236 (no shared file; 0236 only reads `summary.rs`'s helpers).
- **Wave 3:** 0237 after 0236 (same file `trends.rs`) and 0232.
- Outside this set: `history.rs` is also named by [#218](https://github.com/dnegi-dev/pumpen/issues/218) if that is made a task; run it before or after 0236, not beside it. `summary.rs` is not touched by #221, #222, #226 or #227.

## Open questions

Each has the default this design uses.

1. **First day of the week?** Default: Monday. A setting only if asked.
2. **Which muscle does a set count for?** Default: the primary one only. Counting secondary muscles as half a set is common in training literature, but "9½ sets" reads oddly.
3. **What is cardio?** Default: an exercise with `cardio` among its muscles.
4. **How many periods in the bar chart?** Default: 12.
5. **"Not trained" look-back?** Default: 4 periods.
6. **Default bar metric?** Default: Workouts. Time is the alternative if the owner mostly does cardio.

## Out of scope

- Changing what 0193, 0201, 0202 or 0203 settled (the existing rows, the line chart, the history list).
- Body metrics, goals, streaks, notifications.
- IndexedDB indexes ([#218](https://github.com/dnegi-dev/pumpen/issues/218)).
- Creating the issues; the owner decides.

## Deviations

none
