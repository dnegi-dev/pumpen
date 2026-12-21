# 0247 – Past workouts and results: what the market does, and what pumpen shows (design)

| Field | Value |
| --- | --- |
| Issue | #247 (design, no code) |
| Related | [0229 design](0229-tables-and-charts-design.md) (amended here), [0193 design](0193-workout-flow-and-results-design.md), [0201](0201-workout-summary-screen.md), [0202](0202-history-list-and-detail.md), [0203](0203-exercise-progress-on-hub.md), [0221](0221-backup-reminder-and-font-sizes.md), [0244](0244-smaller-ui-sizes.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner asked for a better design of the results at the end of a workout and of past workouts, after looking at what good apps do. After this design is built he sees **which bests he set today and by how much**, every past workout with its bests at a glance, his weeks and months on one calm Trends page, and for each exercise the best weight he lifted at each number of reps. Nothing is added to Home. This task is the design only; it reviews [0229](0229-tables-and-charts-design.md), keeps most of it and adds five tasks (0248 to 0252).

Scope split: the running workout (`screens/workout.rs`, set logging, rest, recommendations during the workout) belongs to the workout design. This design owns the Summary after a workout, History and the workout detail, Trends, exercise progress and the chart and table components in `pumpen-ui`.

## What exists

Read from the code at `efe1ffb`.

| View | Today | Code |
| --- | --- | --- |
| Summary and workout detail | `PageTitle`; `Stat`s duration and sets; person `Choice`; headline "★ 2 new bests" or "First time with 3 exercises"; volume line with "↑ 6 % vs 8 Dec"; facts line; a closed `Disclosure` "Exercises" whose rows say "★ Best 80 kg × 8". **Which** exercise set a best is only visible after opening the `Disclosure`, and by how much is never shown. | `screens/summary.rs`, `stats::{summarize, bests, previous_workout, compare}` |
| History | Month groups ("December 2026"), rows "Tue 15 Dec · Push" with "52 min"; filter by person; "Show older". No count per month, no sign of a best. | `screens/history.rs`, `stats::history_rows` |
| Exercise progress | Best set, est. 1RM `Stat`, a `LineChart` with 3 M / 1 Y / All (default 3 M) and a metric `Choice`, "All N sessions". After a pause of three months the chart opens empty ("No workouts in this range."). One raw `<div>` in `view!` (against [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)). | `screens/exercise.rs` (`Progress`), `stats::{session_points, thin, headline}` |
| Charts | `LineChart` draws its axis and point labels as SVG `text` in `1rem`. The UI scale is the root font size (50 to 200 %, [0221](0221-backup-reminder-and-font-sizes.md), [0244](0244-smaller-ui-sizes.md)), while the SVG scales with its width, so at 200 % the labels double inside a box of fixed width and can overlap each other and the line (read from the code, not yet seen on a phone). | `pumpen-ui/src/chart.rs` |
| Planned, not built | [0229](0229-tables-and-charts-design.md): muscles, week strip and set table on the Summary (#235); Trends with calendar, totals, bars, muscles, cardio and bests (#236, #237); core #231, #232 (both `ready`); components #233, #234. | `docs/tasks/0231` to `0237` |

## What the market does

Only pages that were opened on 2026-12-21. Hevy's own site and help centre, Fitbod's help centre and the Strong help centre refused the fetch (HTTP 403) or were not found; their App Store pages were used instead. Text is summarised, not copied.

| Source (opened) | What it shows | What pumpen takes | Counterpoint for pumpen |
| --- | --- | --- | --- |
| [Hevy, App Store](https://apps.apple.com/us/app/id1458862350) | "monthly, yearly, and multi-year calendars and streak tracking"; "graphs for every exercise"; a PR badge "when you beat your best of the year"; a reviewer praises seeing body parts "by session or even weekly" | A calendar of trained days; per-workout and per-week muscle counts; a badge for a best | No streaks (0193 principle 4). Only all-time bests: a "best of the year" doubles the number of stars and needs a second explanation |
| [Strong, App Store](https://apps.apple.com/us/app/id464254577) | "graphs for Volume and 1RM Progression"; release notes fix "History Workouts may show 0 PRs", so History shows a PR count per workout; a calendar widget "for tracking monthly workouts and weekly streaks" | **A best count on each History row** (task 0251) | No widget: a PWA cannot place one on the home screen |
| [Boostcamp, weekly report](https://www.boostcamp.app/features/weekly-report) | Recaps "your last full week": workouts, time trained, total weight, new PRs, muscle engagement (sets per muscle group), the list of workouts; the first day of the week follows a setting | Confirms 0229's Trends content and its rule that an unfinished period is not judged | No push report on Sunday evening: no account, no server, and the owner dislikes nagging. Monday stays the first day (0229 question 1) |
| [Boostcamp, personal records](https://www.boostcamp.app/features/personal-records) | PR badge on the set when it beats the stored best; Lifetime and This Week boards; per exercise a "Best Performance" table with the best weight at each rep count from 1 to 12 | **A "Best by reps" table on the exercise hub** (0248, 0250); "New bests" of a week on Trends (0237, kept) | Badge during the set belongs to the workout design. A best of set volume (weight × reps) is not added: it overlaps the 1RM and adds a fourth kind |
| [Strava, strength training](https://support.strava.com/hc/en-us/articles/45450432871693-Strength-Training) | Activity: elapsed time, total volume, total sets, a front and back muscle map; a set-by-set log per exercise | Volume and sets as headline numbers (exists); set-by-set table (0229 A4, kept) | Muscle map not built (0229 "Not built"): it needs drawings, means color only and cannot list own muscle groups |
| [Strava, progress summary chart](https://support.strava.com/hc/en-us/articles/28437860016141-Progress-Summary-Chart) | Totals per sport over 1W to 1Y; **tapping the chart opens one week** with the activities behind it; "Compare Date Range" | **A tap on a bar selects that week or month** on Trends (0233, 0236 amended) | A free date-range comparison is not built: the period before is the one comparison people ask for |
| [JEFIT, App Store](https://apps.apple.com/us/app/jefit-gym-workout-tracker/id449810000) | Charts for "volume, muscle focus, weekly sets per muscle"; release notes: exercise charts now "open where your data is" so a pause does not show an empty graph; a calendar view | **Progress opens at the shortest range that has data** (0250) | Recovery charts not built (see Not built) |
| [Fitbod, App Store](https://apps.apple.com/us/app/fitbod-gym-fitness-planner/id1041517543) | A reviewer asks for "a tab or something to locate your personal records" | Bests must be named where they happen, not only in charts: Summary list (0252), History star (0251), Trends table (0237) | — |
| [Liftosaur overview](https://www.liftosaur.com/blog/posts/liftosaur-overview/) | "Week Stats": sets per muscle group against a target range, direct targets and synergists shown apart | Sets per muscle group per week (0229 B3, kept) | No target range: a range is a goal setting (0229 "Not built"). Only the primary muscle counts (0229 question 2) |
| [Apple, Fitness app (iOS 16 guide)](https://support.apple.com/en-lamr/guide/iphone/iph4c34a8a95/16.0/ios) | Activity history in a calendar; trends compare the last 90 days with the last 365 and start only after 180 days; awards for records | Compare finished periods only; show no trend arrow before there is something to compare (0229 principle 4, kept) | A rolling 90/365-day trend needs half a year of data and is hard to explain; the period before is enough |
| [UK Analysis Function, charts](https://analysisfunction.civilservice.gov.uk/policy-store/data-visualisation-charts) | Bar axes start at zero; horizontal bars for long category names; avoid pie charts; label directly instead of a legend; every chart needs a text alternative | `BarList` is horizontal with the count as text; `BarChart` starts at zero; no pie; `summary` text on every chart | — |
| [UK Analysis Function, colours](https://analysisfunction.civilservice.gov.uk/policy-store/data-visualisation-colours-in-charts) | Graphic parts need 3:1 contrast (WCAG 1.4.11), text 4.5:1; color must not be the only means (WCAG 1.4.1); one highlight color against grey for a focus chart, but the grey fails 3:1 so a text alternative is required | One accent for the selected bar, the others lighter **plus** the ▲ mark and the caption in words | The palette guidance is for white backgrounds only; pumpen's dark mode uses its own tokens and is checked on the phone |
| [WCAG 2.2, Understanding Reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html) | Content reflows at 320 CSS px without two-dimensional scrolling; graphics and data tables are excepted, but their cells and the text around them still reflow | Tables reflow into blocks at large text (0234, kept); chart labels move out of the SVG into page text (0249) | — |

**What the research changes.** 0229 holds up: every app that was opened shows a calendar, sets per muscle group, weekly totals and a set-by-set log, which 0229 plans. The research adds four things 0229 does not have: name the bests and their size right after the workout; mark bests in History; best weight per rep count on the exercise hub; and tap a bar to jump to its period. It also finds one fix: chart labels must be page text, not SVG text, to survive 200 %.

## Principles

0193's and 0229's principles hold (one headline, details on demand; calm, no streaks or scores; words and marks, never color alone; one question per view; counts before kilograms; text survives scaling; unfinished periods are not judged). Added here:

1. **A best is named where it happened.** The Summary names each best with its exercise and the step up; History marks the workout; Trends lists the bests of the period; the exercise hub keeps them per rep count. The star "★" and the word "best" always go together.
2. **Never open empty.** A view chooses the first setting that has data (range, period) instead of showing "nothing here".
3. **Home is a door.** No research finding beats the owner's wish for a calm Home; every new view is one tap below History or the exercise hub.

## Design

### Where things live

```text
Home                                         unchanged
├── Start workout → … → Summary              (A) + NEW "New bests" block (0252)
├── History                                  NEW month totals, ★ per row (0251)
│   ├── Trends                               (B) of 0229; NEW tap a bar (0233, 0236)
│   └── month groups → Workout detail        same view as the Summary
└── Exercises → exercise → Progress          NEW opens with data, Best by reps (0250)
```

### (A) The Summary: the moment of a best

0229 (A) stays: muscles trained today, cardio, the week strip and the set table (#235). This design adds one block right under the headline, open, because it is the answer to the first question after a workout: "What did I beat?"

```text
Push · Tue 15 Dec · Gym B                       PageTitle (as today)
52 min          18 sets                          Stat Stat (as today)
duration        2 people
( Anna | Ben )                                   Choice (as today)
★ 2 new bests                                    Heading (as today)
★ Leg press      80 kg × 8      ↑ 2.5 kg         NEW MenuGroup, one MenuRow per best
★ Chest press    1RM 61 kg      ↑ 1 kg             title: "★ " + exercise; value: set + step
4 250 kg volume · ↑ 6 % vs 8 Dec                 (as today)
6 of 6 exercises · 18 sets · 48 min              (as today)
Trained today …  This week …                     0229 A1 to A3 (#235)
▸ Exercises                                      (as today, with 0229 A4)
```

- **Question:** "What did I beat today, and by how much?"
- **Rows:** one per exercise with a best, in the order of the workout, at most **5** (assumption), then a row "and 2 more" that opens the "Exercises" `Disclosure`. Kind and text: heaviest weight "80 kg × 8" with "↑ 2.5 kg"; best est. 1RM "1RM 61 kg" with "↑ 1 kg" (only when the weight is not also a best, the summary's existing priority); highest level "Level 9 × 12" with "↑ 1 level"; longest set "4:10" with "↑ 0:20". The step is the new value minus the person's best before this workout of the same kind (`stats::previous_best`, task 0248).
- **A tap** on a row opens the exercise hub at its Progress group (`Screen::Exercise`), where the chart shows the new point as "Best".
- **Hidden** when there is no best. A first time keeps today's headline ("First time with 3 exercises") and no list: a first time is not a best (0193).
- **Without color:** "★" and the word in the heading; the step has an arrow and a unit. **200 %:** `MenuRow` wraps the value under the title when it does not fit (as today). **Dark mode:** tokens as today.
- **No confetti, no sound, no vibration** (assumption that fits 0193's calm principle; a vibration at the end of a workout is the workout design's call).

### (B) History: the list as an overview

```text
History                                          PageTitle (as today)
( Everyone | Anna | Ben )                        Choice (as today)
Trends                         3 this week  ›    0229 row (#236)
December 2026 · 9 workouts · 7 h 50 min          NEW MenuGroup header with totals
  Tue 15 Dec · Push · ★ 2            52 min  ›   NEW "★ 2" when the workout has bests
  Sun 13 Dec · Legs                  61 min  ›
November 2026 · 12 workouts · 10 h 5 min
  …
Show older                                       (as today)
```

- **Question of the header:** "How much did I train this month?" The number of workouts and their summed time in the list as filtered (everyone or one person), using the same durations the rows show. The current month counts what is there; there is no comparison in the header (principle 4 of 0229).
- **Question of the star:** "When did I set bests?" "★ N" at the end of the row title: the number of exercises with a best in that workout, for the filtered person, or for anyone with "Everyone" (counted per person and exercise, so two people with a best on the same machine count 2). From `stats::best_events` (#232), computed once on load.
- **Without color:** the star and the number are text. **200 %:** the title wraps as today; the header wraps (it is page text). **Empty:** unchanged ("No workouts yet").

### (C) Workout detail

The Summary view with fixing and removing, as today. It gets everything of (A) automatically, because both are `WorkoutSummary`. No other change.

### (D) Trends: weeks and months

0229 (B) stays as designed (#236, #237): one person, Week or Month, `StepNav`, `CalendarGrid`, two `Stat`s with the change against the finished period before, cardio, muscles, "Not trained", the bar chart of the last 12 periods and the "New bests" table. One change from the research (Strava):

- **A tap on a bar selects its period.** The calendar, the `Stat`s, muscles and bests change to that week or month, exactly as if `StepNav` had stepped there; the chart stays on the same 12 periods while the selected one is among them, else it re-anchors so the selected period is the newest bar. The tap target of a bar is its full column, from the top of the plot to the x labels, and as wide as the column pitch (about 29 px at 390 px with 12 bars; assumption: above the 24 px minimum of WCAG 2.2 target size, which was not opened for this design). Bars stay readable without a tap; the `StepNav` remains the main way and the keyboard way.
- **Opens with data:** when the current week has no workout and the person trained before, Trends still opens on the current week (it is "now"), but the bar chart shows where the last workouts were, so one tap reaches them. No automatic jump: an empty current week is a true answer.

### (E) Exercise progress

```text
Progress                                         MenuGroup header (as today)
( Anna | Ben )                                   Choice (as today)
80 kg × 8                Est. 1RM 101 kg         Stat Stat (as today)
Best · 15 Dec            ↑ 4 kg in 1 year
[ line chart ]                                   LineChart, labels now page text (0249)
( 3 M | 1 Y | All )  ( Best | 1RM | Volume )     Choice Choice; opens at 1 Y here (0250)
▸ Best by reps                                   NEW Disclosure, closed (0250)
    Reps   Best        Date                      Table
    1      100 kg      2 Nov
    5      90 kg       15 Dec ★
    8      80 kg       15 Dec ★
    10     75 kg       8 Dec
▸ All 23 sessions                                (as today)
```

- **Opens where the data is.** The range `Choice` starts at the shortest range with **at least 2 sessions** (assumption) of the chosen person: 3 M, else 1 Y, else All (`stats::range_with_data`, 0248). The owner's own choice of range is kept while the hub is open, as today.
- **Best by reps.** Question: "What can I lift for 8?" (the question behind choosing a weight). Weight exercises only. One row per rep count from **1 to 12** (assumption, as Boostcamp) that the person ever did: the heaviest weight at exactly that number of reps and the date it was first lifted. A row whose weight is also lifted at **more** reps elsewhere is left out (it says nothing new: 90 kg × 8 beats 85 kg × 5). A row set in the person's newest session of the exercise gets "★" after the weight (it was set last time). Hidden for level and duration exercises and with fewer than 2 rows. A row opens the workout detail of its date.
- **No raw HTML.** The `<div>` around the 1RM `Stat` and its caption becomes a `Stack` (ADR 0010).

### Chart labels that survive 200 %

`LineChart` keeps drawing line, dots and grid lines in SVG, but its text moves out (0249): the low and high value above the grid lines and the first and last date under the plot become page text in a row above and below the SVG, as `BarChart` does already in 0233; the labels of emphasised points (the best and the newest) move to one line of page text under the chart, in the order of the points ("Best 80 kg · 77.5 kg"); the ringed dots stay in the SVG. The props do not change, so no screen has to change with it. The `summary` text alternative stays. Marks keep their size in SVG units, so at 50 % they do not shrink below about 6 px dots (assumption).

### Empty and one-session states

| View | Empty | One session |
| --- | --- | --- |
| Summary "New bests" | hidden | hidden (a first time is not a best) |
| History header and star | "No workouts yet" as today | "December 2026 · 1 workout · 52 min"; no star (no earlier sets) |
| Trends | 0229 table (no Trends row while History is empty) | 0229 table; one bar, 11 base lines; tapping a base-line bar selects that empty period |
| Exercise progress | "No sets yet…" as today | headline only as today; no Best by reps (fewer than 2 rows); range `Choice` hidden as today |

### Reading without color, dark mode, 50 % and 200 %

| View | Without color | Dark mode | 50 % and 200 % |
| --- | --- | --- | --- |
| New bests rows | "★", arrow and unit as text | tokens | value wraps under the title (MenuRow) |
| History header and star | text | tokens | header is page text and wraps |
| BarChart tap | the selected bar has ▲ and the caption names it in words | tokens | tap target is the column, which scales with the width, not with the text |
| LineChart labels | labels are text, the best is named in the caption | tokens | labels wrap as page text; nothing is drawn as SVG text |
| Best by reps | "★" and dates as text | tokens | `Table` reflows (0234) |

## Pure functions in `pumpen-core`

0231 and 0232 stay as specified. Task 0248 adds to `stats.rs` (integer arithmetic, ADR 0005; natively tested):

| Function | Purpose |
| --- | --- |
| `previous_best(person, exercise, kind, earlier: &[Set]) -> Option<i64>` | The person's best value of `kind` in `earlier` live stopped sets (grams for weight and 1RM, the level, ms for a set). The Summary's step is the new value minus this |
| `RepBest { reps, weight: Grams, at: Timestamp, workout: RecordId, set: RecordId }`, `rep_bests(person, exercise, sets, max_reps) -> Vec<RepBest>` | For each rep count 1 to `max_reps` that was done, the heaviest weight at exactly that count, the first time it was lifted; rows dominated by a heavier or equal weight at more reps are dropped; sorted by reps |
| `range_with_data(person, exercise, sets, now, min_sessions) -> Range` | The shortest of `Months3`, `Year`, `All` with at least `min_sessions` sessions |

## Not built, and why

0229's list holds (streaks, intensity shades, body map, pie, volume per muscle, average rest, year view, Home charts, comparing people, calories, sharing). Added after this research:

| Idea | Why not | Counterpoint |
| --- | --- | --- |
| Muscle recovery percentages (JEFIT, Fitbod) | an estimate from a model pumpen does not have; a "fatigued" muscle reads as an order not to train | It answers "what should I train today?". A plan already answers that for the owner |
| Weekly set targets per muscle with a range (Liftosaur, JEFIT) | a goal setting per muscle to manage; turns Trends into a to-do list | If the owner asks, a target line in the 0237 `BarList` is small |
| "Best of the year" badges (Hevy) | a second kind of star needs a second explanation and doubles the stars | Keeps stars coming after years of training. Revisit if all-time bests become rare |
| Max set volume as a best kind (Boostcamp) | overlaps the est. 1RM and the per-rep table; a fourth kind lengthens the list | — |
| A Sunday report or a push notification (Boostcamp) | no server, no account; the owner dislikes nagging | Trends shows the same on demand |
| Free date-range comparison (Strava) | one comparison, the period before, is what people ask | — |
| Rolling 90 / 365-day trends (Apple) | needs half a year of data and a hard explanation | — |
| Share cards and images (Hevy, Boostcamp, JEFIT) | out of scope as in 0193 | Popular, but the owner trains with friends in person |
| Confetti or a vibration for a best | calm (0193); vibration during the workout is the workout design's | A small animation is cheap; not now |

## Review of 0229's tasks

| Issue | Decision | Why |
| --- | --- | --- |
| [#231](0231-core-trends-periods-and-totals.md) | keep | Research confirms periods, totals, sets per primary muscle |
| [#232](0232-core-best-events.md) | keep | Also feeds the History star (0251) |
| [#233](0233-ui-bar-list-and-bar-chart.md) | **amend**: `BarChart` gets an optional `on_select` (tap a column) | Strava: tap a week to see it |
| [#234](0234-ui-calendar-grid-table-and-step-nav.md) | keep | Table also serves Best by reps |
| [#235](0235-summary-muscles-week-and-set-table.md) | keep | The bests block is a separate task (0252) on the same file, after it |
| [#236](0236-trends-screen-calendar-and-totals.md) | **amend**: a tap on a bar selects its period | as #233 |
| [#237](0237-trends-muscles-cardio-and-bests.md) | keep | Boostcamp's weekly report confirms the content |

No issue is superseded; no spec is duplicated.

## Tasks

| # | Title | Depends on | Files touched | Model |
| --- | --- | --- | --- | --- |
| [0248](0248-core-previous-best-and-rep-bests.md) | Core: previous best, best weight per rep count, range with data | 0232 | `pumpen-core/src/stats.rs` | Sonnet |
| [0249](0249-ui-line-chart-text-labels.md) | UI: line chart labels as page text | 0233 | `pumpen-ui/src/chart.rs` | Sonnet |
| [0250](0250-exercise-progress-range-and-rep-bests.md) | Exercise progress: opens where the data is, best by reps | 0248, 0234 | `pumpen-web/src/screens/exercise.rs` | Sonnet |
| [0251](0251-history-month-totals-and-bests.md) | History: month totals and new bests per workout | 0236, 0232 | `pumpen-web/src/screens/history.rs` | Sonnet |
| [0252](0252-summary-new-bests-named.md) | Summary: name the new bests and their step | 0235, 0248 | `pumpen-web/src/screens/summary.rs` | Sonnet |

Chains by file, together with 0229's tasks:

- `pumpen-core/src/stats.rs`: #232 → 0248.
- `pumpen-ui/src/chart.rs`: #233 → 0249.
- `pumpen-web/src/screens/summary.rs`: #235 → 0252.
- `pumpen-web/src/screens/history.rs`: #236 → 0251.
- `pumpen-web/src/screens/trends.rs`: #236 → #237.
- `pumpen-web/src/screens/exercise.rs`: 0250 alone.

Waves:

- **Wave 1, in parallel:** #231, #232, #233, #234 (no shared file).
- **Wave 2, in parallel:** 0248 (after #232), 0249 (after #233), #235 and #236 (after #231, #233, #234).
- **Wave 3, in parallel:** #237 (after #236, #232), 0250 (after 0248, #234), 0251 (after #236, #232), 0252 (after #235, 0248).
- Outside this set: `summary.rs` also holds helpers the workout screen uses (`FixSetDialog`, `reps_field`, `load_field`); a workout-design task that changes them must not run beside #235 or 0252. `history.rs` is also named by [#218](https://github.com/dnegi-dev/pumpen/issues/218) (indexes).

## Assumptions

Every number below is invented for this design and may change after the owner's first look on the phone: at most 5 rows in the Summary's bests block; rep counts 1 to 12 in Best by reps (taken from Boostcamp); at least 2 sessions for a range to count as "with data"; about 29 px bar pitch and the 24 px target minimum; dots of about 6 px at 50 %. Also assumed: Hevy's monthly report and muscle chart pages, Fitbod's weekly set targets and the Strong help centre could not be opened, so nothing in this design relies on them.

## Out of scope

- The running workout, rest, and recommendations during it (workout design).
- Changing what 0193, 0201, 0202 or 0203 settled beyond the rows named above.
- Body metrics, goals, streaks, notifications, sharing.

## Deviations

none
