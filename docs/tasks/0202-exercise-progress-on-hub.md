# 0202 – Exercise hub: progress

| Field | Value |
| --- | --- |
| Issue | to be created |
| Related | [0193 design](0193-workout-flow-and-results-design.md#progress-of-one-exercise), [0174](0174-exercises-library-and-hub.md), [0195](0195-core-exercise-progress-series.md), [0197](0197-ui-line-chart-and-stat.md) |

## Goal

Opening an exercise shows at once how the person is doing on it: the best set, a simple chart over time, and on demand every session, without a new screen.

## Context

The exercise hub (`pumpen-web/src/screens/exercise.rs`, task 0174) shows Details, Trains, Types, the machines and a remove row, two levels below Home. [0195](0195-core-exercise-progress-series.md) provides `metrics_for`, `Range`, `session_points`, `thin` and `headline`; [0194](0194-core-workout-summary-and-bests.md) provides `e1rm`; [0197](0197-ui-line-chart-and-stat.md) provides `LineChart` and `Stat`. Only edit `screens/exercise.rs`.

## Design

- A `MenuGroup` with the header "Progress" above the existing groups.
- **Person:** the active person by default; a `Choice` of the people who have a stopped set of this exercise, shown only when more than one has.
- **Headline:** a `Stat` with the best set of the range ("80 kg × 8", label "Best · 15 Dec"); for Weight a second `Stat` "Est. 1RM 101 kg" with the change over the range ("↑ 6 kg in 3 months") and the caption "estimated one-rep max (Epley)".
- **Chart:** `LineChart` of `thin(session_points(...), 60)`; x is the timestamp, y the value; the best point has `emphasis` and the label "Best 80 kg"; the newest point is labelled with its value; `summary` is a sentence such as "Leg press, best set per workout, 14 workouts from 60 kg to 80 kg, best 80 kg on 15 Dec"; x labels the first and last date; y labels the min and max in the metric's unit.
- **Choices:** range (3 M, 1 Y, All; default 3 M) and metric (from `metrics_for`; default the first), both shown only when the person has two or more sessions.
- **Sessions:** a closed `Disclosure` "All 14 sessions" with rows "15 Dec · 80 kg × 8, 8, 6" newest first; tapping one opens the workout detail ([0201](0201-history-list-and-detail.md)) if that screen exists, else nothing.
- **Empty and single:** no stopped set: "No sets yet. Your progress shows here after the first workout."; one session: the headline only.
- Sets are loaded once when the hub opens and filtered to this exercise.

## Acceptance criteria

1. **Given** an exercise with 14 sessions of the active person, **when** the hub opens, **then** the Progress group shows the best set, the estimated 1RM with its change, and a chart of the last 3 months. Check: phone
2. **Given** the range "All" and 200 sessions, **when** chosen, **then** the chart shows at most 60 points and still marks the best. Check: phone
3. **Given** a Level exercise, **when** the hub opens, **then** the metrics are Level and Reps and no 1RM is shown. Check: phone
4. **Given** two people with sets, **when** the other person is chosen, **then** headline, chart and sessions are theirs. Check: phone
5. **Given** a screen reader, **when** the chart is focused, **then** it reads the summary sentence. Check: phone
6. **Given** no sets, **when** the hub opens, **then** the empty text is shown and no chart or Choice. Check: phone
7. **Given** one session, **when** the hub opens, **then** only the headline is shown. Check: phone
8. **Given** dark mode and a 390 px screen, **when** the hub opens, **then** the chart is readable and nothing scrolls sideways. Check: phone

## Out of scope

- Comparing two people in one chart.
- Charts of several exercises or muscle groups.

## Deviations

none
