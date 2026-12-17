# 0198 – UI: line chart and stat

| Field | Value |
| --- | --- |
| Issue | #198 |
| Related | [0193 design](0193-workout-flow-and-results-design.md#chart-and-stat-components-in-pumpen-ui), [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

`pumpen-ui` has the generic pieces the result screens need: a small line chart drawn as inline SVG, a stat with a large number and a change, and an optional caption under each avatar of the carousel.

## Context

`pumpen-ui` has no chart. Icons (`icon.rs`) and the magic button's ring (`magic_button.rs`) already draw inline SVG; colors come from the tokens in `layout.rs` (`--pu-accent`, `--pu-muted`, `--pu-border`, `--pu-fg`), which follow dark mode through `light-dark()`. Styling stays in Rust: each module exports `pub const CSS: &str`, joined in `style.rs` (ADR 0001). No domain words in names, props or text (ADR 0010). `CarouselItem` (`carousel.rs`) has `key`, `image`, `initials`, `color`, `dimmed`.

## Design

New module `chart.rs`:

- `pub struct ChartPoint { pub x: f64, pub y: f64, pub label: String, pub emphasis: bool }`.
- `LineChart(points: Signal<Vec<ChartPoint>>, summary: Signal<String>, x_labels: Signal<(String, String)>, y_labels: Signal<(String, String)>, #[prop(default = 180)] height: u32)`.
  - `svg` with `viewBox="0 0 358 {height}"`, `width: 100%`, `role="img"`, `aria-label` = summary; marks inside are `aria-hidden`.
  - A pure function `layout(points, width, height) -> Vec<(f64, f64)>` maps x and y to the box with a 10 % y padding and the y range from the minimum (not zero); it is unit-tested.
  - Polyline in `--pu-accent`, 2 px; points as circles of radius 3; an emphasis point radius 6 with a ring and its label as SVG text next to it; two horizontal grid lines with the y labels and the two x labels in `--pu-muted`, caption size.
  - One point: a dot, no line. No points: renders nothing.
- `Stat(value: Signal<String>, label: String, #[prop(optional)] change: Option<Signal<String>>, #[prop(optional)] trend: Option<Signal<Trend>>)` with `pub enum Trend { Up, Down, Flat }`: the change text is prefixed "↑", "↓" or "→"; Down uses `--pu-muted`, never the danger color. Two `Stat`s sit side by side in a `Row`.
- `pub const CSS` for both, joined in `style.rs`; `chart` registered in `lib.rs`.

In `carousel.rs`: `CarouselItem` gets `pub caption: Option<String>`, shown in caption size under the avatar, also for the smaller neighbours. Existing callers add `caption: None`.

## Acceptance criteria

1. **Given** five points, **when** `layout` runs, **then** all mapped points lie inside the box, the lowest y is near the bottom padding and the highest near the top. Check: test
2. **Given** all points with the same y, **when** `layout` runs, **then** it does not divide by zero and draws them on one line in the middle. Check: test
3. **Given** a chart, **when** rendered, **then** the `svg` has `role="img"` and the summary as `aria-label`, and the emphasis point shows its label as text. Check: test (rendered HTML) and phone
4. **Given** dark mode, **when** the chart and stat are shown, **then** lines and labels follow the tokens and stay readable. Check: phone
5. **Given** a 390 px wide screen at UI scale 100 % and 150 %, **when** a chart is shown, **then** it fits without horizontal scroll. Check: phone
6. **Given** `Stat` with `Trend::Down`, **when** rendered, **then** the text starts with "↓" and uses the muted color. Check: test
7. **Given** a carousel item with a caption, **when** shown, **then** the caption is under the avatar; without it the carousel looks as before. Check: phone
8. **Given** `chart.rs`, **when** its own `module_has_no_domain_words` test runs (like the one in `bottom_bar.rs`), **then** it passes. Check: test

## Out of scope

- Bar charts, tooltips, zoom, touch interaction on the chart.
- Any screen using them.

## Deviations

- `CarouselItem.caption` adds `caption: None` to the two existing callers in `pumpen-web` (`screens/start.rs`, `screens/workout.rs`), one line each, to keep it compiling.
- A carousel with at least one caption grows from 7.5 rem to 9 rem (class `pu-carousel-captioned`) so the caption has room; without captions the height is unchanged.
- Criterion 3 "rendered HTML" test is not possible: `pumpen-ui` builds with `csr` only, and Leptos cannot render to HTML without `ssr`. `role`, `aria-label` and the emphasis label were checked in Chromium instead; unit tests cover `layout`, the emphasis label position, the trend text and class, and the domain-word check.
- `y_labels` is `(low, high)`, `x_labels` is `(first, last)`.
