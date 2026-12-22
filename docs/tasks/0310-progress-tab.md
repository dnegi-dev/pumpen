# 0310 – Progress tab: readable history and one sentence about the month

| Field | Value |
| --- | --- |
| Issue | #310 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0236](0236-trends-screen-calendar-and-totals.md), [0251](0251-history-month-totals-and-bests.md) |

## Goal

"How am I doing?" is answered on one screen, in words first, with the charts behind it.

## Context

History breaks names ("Full body / A"), cuts durations to "50 …" and shows an unexplained "★ 4". The running month is not compared with the one before. The daily persona compared 9 and 11 workouts by hand. The load time of History with a year of data (#218) is a known open point; do not make it worse. Needs #300, #302 and #306.

## Design

The tab "Progress", from top to bottom:

1. **One sentence:** "9 workouts in December, 2 more than by this day in November." Fewer is said plainly, without an arrow or color: "By this day in November it was 11."
2. **The week** as on Today, and the running month as a calendar. A day with a workout opens it.
3. **"Getting stronger":** up to 3 exercises whose best weight rose the most in percent over the last 90 days: "Leg press 72.5 → 80 kg". A tap opens the exercise. Hidden with fewer than 3 sessions each.
4. **Workouts** by month. A row has two lines: "Full body A" with "50 min" at the right, below it "Sun 20 Dec" and, in the reward color, "2 new bests". Nothing is cut off. The first 10 are shown, then "Show more".
5. **"All charts"** opens Trends as it is today, with values shown on the bars.

- With 2 or more people the choice of the person stays on top; it starts with the active person, not with everyone.
- `MenuRow` gets a second line for this (`detail`), and its right value wraps below the title when it does not fit, instead of "4 t…". This also fixes Plans, Exercises, Settings and "Screen during a workout".

## Acceptance criteria

1. **Given** 9 workouts this month and 7 by the same day of the last one, **then** the sentence says 2 more. Check: test of the text, browser
2. **Given** 390 px and 100, 130 and 200 %, **then** no name breaks inside "Full body A" at 100 %, and no row shows "…" at any size. Check: browser, for History, Plans, Exercises, Settings and Machines
3. **Given** three exercises that rose, **then** they are listed with first and best value; a value that fell is not. Check: test and browser
4. **Given** no workouts, **then** a friendly empty state leads to Today. Check: browser
5. **Given** a year of data (150 workouts, 3,000 sets), **then** the tab opens no slower than History before; both times are in the PR. Check: browser
6. **Given** everything reachable in History and Trends before, **then** it still is. Check: browser

## Out of scope

- New charts, and the index work of #218.

## Deviations

none
