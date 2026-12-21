# 0233 – UI: bar list and bar chart

| Field | Value |
| --- | --- |
| Issue | #233 |
| Related | [0229 design](0229-tables-and-charts-design.md#components-in-pumpen-ui), [0247 design (D)](0247-past-workouts-and-results-design.md#d-trends-weeks-and-months), [0198](0198-ui-line-chart-and-stat.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

Screens can show counts per category as labelled horizontal bars, and a value per period as a small column chart, readable without color, in dark mode and at 200 % UI scale.

## Context

`pumpen-ui/src/chart.rs` has `LineChart`, `ChartPoint`, `Stat`, `Trend` and its `CSS` const, which `style.rs` already includes. It draws inline SVG with `viewBox` width 358.

- **Dependencies:** none.
- **Files:** `pumpen-ui/src/chart.rs` only (its `CSS` grows; `style.rs` and `lib.rs` need no change).

## Design

- **`BarList`**: props `items: Signal<Vec<BarItem>>` with `BarItem { label: String, value: f64, value_label: String }`, `summary: String`. HTML, not SVG: per item a line with the label left and `value_label` right (tabular numbers), and under it a track (`--pu-border`) with a bar (`--pu-accent`) whose width is `value / max` of the list; a value above 0 has at least a 4 px bar. The list has `role="list"`, each item `role="listitem"`; the summary is a visually hidden text. No items render nothing.
- **`BarChart`**: props `bars: Signal<Vec<Bar>>` with `Bar { value: f64, selected: bool, partial: bool }`, `caption: Signal<String>`, `x_labels: Signal<(String, String)>`, `summary: Signal<String>`, `height: u32` (default 120). Caption above and the two x labels below the svg are HTML, so they wrap at 200 %. The svg (`viewBox` width 358, `role="img"`, `aria-label` = summary) draws only marks: columns from a zero base line, equal width with gaps; the selected column is solid `--pu-accent` and has a small triangle under it; other columns use the accent at reduced opacity; a `partial` column has a dashed outline; a value of 0 draws a 2 px base line. The y scale starts at 0 (counts and times, unlike `LineChart`). An optional prop `on_select: Option<Callback<usize>>` (amended by [0247](0247-past-workouts-and-results-design.md#d-trends-weeks-and-months)): when set, each column has a transparent tap target as wide as the column pitch and as high as the plot, which reports the column index; the targets are hidden from screen readers (the caller offers another way to select, such as a step control), and a pressed column shows the same press feedback as other controls. A pure `bar_layout(values, width, height) -> Vec<(x, y, w, h)>` holds the math and is unit-tested.
- No domain words in code, props or CSS (the existing test `module_has_no_domain_words` covers the file).

## Acceptance criteria

1. **Given** 12 values with one of 0, **when** `bar_layout` runs, **then** all columns fit inside 358 wide, have equal width, the highest reaches the top padding, and the 0 column has height 0 (drawn as base line). Check: test
2. **Given** all values 0, **when** laid out, **then** nothing divides by zero. Check: test
3. **Given** a `BarList` with counts 8, 6 and 4, **when** shown, **then** each line shows label and count as text and the bars have widths 100 %, 75 % and 50 %. Check: test (width helper) and phone
4. **Given** a selected and a partial bar, **when** the chart shows, **then** the selected one has the triangle mark and the partial one a dashed outline, both visible in grayscale. Check: phone
5. **Given** dark mode and 200 % UI scale on a 390 px screen, **when** both components show, **then** nothing overlaps or scrolls sideways and labels wrap. Check: phone
6. **Given** a screen reader, **when** the chart is focused, **then** it reads the summary. Check: phone
7. **Given** `on_select` and 12 bars on a 390 px screen, **when** the 4th column is tapped anywhere between the top of the plot and the base line, **then** the callback gets 3; without `on_select` a tap does nothing. Check: phone
8. **Given** 12 bars in 358 units, **when** the tap targets are laid out, **then** they touch without gaps and do not overlap (pure helper). Check: test

## Out of scope

- Stacked or grouped bars, negative values, axes with ticks.

## Deviations

none
