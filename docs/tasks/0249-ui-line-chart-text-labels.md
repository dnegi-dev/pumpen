# 0249 – UI: line chart labels as page text that wraps at 200 %

| Field | Value |
| --- | --- |
| Issue | #249 |
| Related | [0247 design](0247-past-workouts-and-results-design.md#chart-labels-that-survive-200-), [0198](0198-ui-line-chart-and-stat.md), [0233](0233-ui-bar-list-and-bar-chart.md), [0221](0221-backup-reminder-and-font-sizes.md), [0244](0244-smaller-ui-sizes.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

The progress chart of an exercise stays readable at every UI size from 50 % to 200 %: its numbers and dates are page text that wraps, not SVG text that grows inside a box of fixed width.

## Context

`LineChart` in `pumpen-ui/src/chart.rs` draws grid lines, the line, dots and all its text in one SVG with `viewBox` width 358. The text uses `font-size: var(--pu-text-caption)` (1 rem). The UI size is the root font size, so at 200 % the labels are twice as large while the SVG keeps its width: the y labels, the x labels and the labels of emphasised points can overlap each other and the line. [0233](0233-ui-bar-list-and-bar-chart.md) already puts the caption and x labels of `BarChart` outside its SVG.

- **Dependencies:** 0233 (same file).
- **Files:** `pumpen-ui/src/chart.rs` only.

## Design

- **Props unchanged:** `points`, `summary`, `x_labels`, `y_labels`, `height`. No screen has to change.
- **Above the SVG:** the high y label as caption text, left aligned. **Below the SVG:** a row with the low y label and, in a second row, the first x label left and the last x label right (both wrap). All page text in `--pu-muted`, caption size, tabular numbers.
- **Emphasised points:** the dot and ring stay in the SVG; their labels move to one line of page text under the x labels, joined by " · " in the order of the points ("Best 80 kg · 77.5 kg"). No SVG `text` element remains.
- **Grid lines** stay at 10 % and 90 % of the plot; the plot height is `height` minus no label band (the band was for SVG text).
- **Screen readers:** the label text is visible; the SVG keeps `role="img"` and `aria-label` = `summary`, and the page text is marked `aria-hidden="true"` so a screen reader reads the summary once.
- **Marks at small sizes:** dot radii stay in SVG units (3 and 6, ring 9), so they do not depend on the UI size.
- A test asserts that the rendered SVG markup of a chart with labels contains no `<text` (render with `leptos::ssr` helpers if available in tests, else test the pure helper that builds the label lines).

## Acceptance criteria

1. **Given** a chart with labels, **when** it renders, **then** the SVG contains no text element and the labels are page text around it. Check: test
2. **Given** 200 % UI size on a 390 px screen, **when** the Progress of an exercise shows, **then** no label overlaps another label or the line, and nothing scrolls sideways. Check: phone
3. **Given** 50 % UI size, **when** the chart shows, **then** labels are small but readable and the dots are still visible. Check: phone
4. **Given** a best and a newest point, **when** the chart shows, **then** the line under it reads "Best 80 kg · 77.5 kg" and both dots are ringed. Check: phone
5. **Given** a screen reader, **when** the chart is focused, **then** it reads the summary once. Check: phone
6. **Given** the module, **when** the domain-word test runs, **then** it passes. Check: test

## Out of scope

- Tapping a point.
- More than two y labels or tick marks.
- Changing `BarChart`, `BarList` or `Stat`.

## Deviations

none
