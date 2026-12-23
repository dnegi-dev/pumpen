//! Small line chart drawn as inline SVG, and a stat with a large value and a change.
//! Generic, no domain words (ADR 0010). Colors come from the tokens in `layout.rs`.

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-bar-plot {
  position: relative;
  container-type: inline-size;
}
.pu-bar-number {
  position: absolute;
  transform: translateX(-50%);
  font-size: 3cqw;
  line-height: 1.2;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
  pointer-events: none;
  color: var(--pu-fg);
}
.pu-chart {
  display: block;
  width: 100%;
  height: auto;
  overflow: visible;
}
.pu-chart-grid {
  stroke: var(--pu-border);
  stroke-width: 1;
}
.pu-chart-line {
  fill: none;
  stroke: var(--pu-accent);
  stroke-width: 2;
  stroke-linejoin: round;
  stroke-linecap: round;
}
.pu-chart-dot {
  fill: var(--pu-accent);
}
.pu-chart-ring {
  fill: none;
  stroke: var(--pu-accent);
  stroke-width: 2;
}
.pu-line-chart {
  display: flex;
  flex-direction: column;
  gap: var(--pu-space-1);
}
.pu-chart-label {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-variant-numeric: tabular-nums;
  color: var(--pu-muted);
  overflow-wrap: anywhere;
}
.pu-chart-axis {
  display: flex;
  justify-content: space-between;
  gap: var(--pu-gap-s);
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-variant-numeric: tabular-nums;
  color: var(--pu-muted);
}
.pu-chart-axis > span {
  min-width: 0;
  overflow-wrap: anywhere;
}
.pu-stat-row {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(6rem, 100%), 1fr));
  gap: var(--pu-gap-s);
  text-align: center;
}
.pu-stat {
  display: flex;
  flex-direction: column;
  flex: 1 1 0;
  min-width: 0;
  gap: var(--pu-space-1);
  color: var(--pu-fg);
}
.pu-stat-value {
  font-size: var(--pu-text-display);
  line-height: var(--pu-leading-display);
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  overflow-wrap: anywhere;
}
.pu-stat-label {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-stat-change {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 700;
  color: var(--pu-accent-text);
}
.pu-stat-change-down,
.pu-stat-change-flat {
  color: var(--pu-muted);
}
.pu-chart-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
  border: 0;
}
.pu-bar-list {
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-s);
  margin: 0;
  padding: 0;
  list-style: none;
  color: var(--pu-fg);
}
.pu-bar-item {
  display: flex;
  flex-direction: column;
  gap: var(--pu-space-1);
  min-width: 0;
}
.pu-bar-line {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: var(--pu-gap-s);
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body, 1.4);
}
.pu-bar-label {
  min-width: 0;
  overflow-wrap: anywhere;
}
.pu-bar-value {
  flex: none;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}
.pu-bar-track {
  height: 0.5rem;
  border-radius: 0.25rem;
  background: var(--pu-border);
  overflow: hidden;
}
.pu-bar-fill {
  height: 100%;
  min-width: 4px;
  border-radius: 0.25rem;
  background: var(--pu-accent);
}
.pu-bar-chart {
  display: flex;
  flex-direction: column;
  gap: var(--pu-space-1);
  color: var(--pu-fg);
}
.pu-bar-caption {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
  overflow-wrap: anywhere;
}
.pu-bar-axis {
  display: flex;
  justify-content: space-between;
  gap: var(--pu-gap-s);
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-bar-axis > span {
  min-width: 0;
  overflow-wrap: anywhere;
}
.pu-bar-col {
  fill: var(--pu-accent);
  fill-opacity: 0.4;
}
.pu-bar-col-selected {
  fill-opacity: 1;
}
.pu-bar-col-partial {
  fill-opacity: 0.15;
  stroke: var(--pu-accent);
  stroke-width: 1.5;
  stroke-dasharray: 3 2;
}
.pu-bar-col-selected.pu-bar-col-partial {
  fill-opacity: 0.6;
}
.pu-bar-base {
  stroke: var(--pu-border);
  stroke-width: 1;
}
.pu-bar-mark {
  fill: var(--pu-accent);
}
.pu-bar-hit {
  fill: transparent;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-bar-hit:active {
  fill: var(--pu-accent-tint);
}
"##;

/// Width of the chart's drawing box in SVG units; the svg scales to its container.
const VIEW_WIDTH: f64 = 358.0;
/// Sideways padding so dots and their rings are not cut.
const PAD_X: f64 = 8.0;

/// One point of a `LineChart`. `label` is drawn next to the point when `emphasis` is set.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub emphasis: bool,
}

/// Direction of a change shown by `Stat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Up,
    Down,
    Flat,
}

/// Maps the points into a `width` x `height` box: x spread over the box minus a small side padding,
/// y from the minimum (not zero) to the maximum with 10 % padding top and bottom, larger y higher up.
/// Equal x or equal y values land in the middle instead of dividing by zero.
pub fn layout(points: &[ChartPoint], width: f64, height: f64) -> Vec<(f64, f64)> {
    if points.is_empty() {
        return Vec::new();
    }
    let (min_x, max_x) = range(points.iter().map(|p| p.x));
    let (min_y, max_y) = range(points.iter().map(|p| p.y));
    let pad_y = height * 0.1;
    let (left, right) = (PAD_X, width - PAD_X);
    points
        .iter()
        .map(|p| {
            let fx = if max_x > min_x {
                (p.x - min_x) / (max_x - min_x)
            } else {
                0.5
            };
            let fy = if max_y > min_y {
                (p.y - min_y) / (max_y - min_y)
            } else {
                0.5
            };
            (
                left + fx * (right - left),
                height - pad_y - fy * (height - 2.0 * pad_y),
            )
        })
        .collect()
}

fn range(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
}

/// The change text of a `Stat`: the arrow for the trend, a space, the text.
fn change_text(trend: Option<Trend>, change: &str) -> String {
    let arrow = match trend {
        Some(Trend::Up) => "↑ ",
        Some(Trend::Down) => "↓ ",
        Some(Trend::Flat) => "→ ",
        None => "",
    };
    format!("{arrow}{change}")
}

fn change_class(trend: Option<Trend>) -> &'static str {
    match trend {
        Some(Trend::Down) => "pu-stat-change pu-stat-change-down",
        Some(Trend::Flat) => "pu-stat-change pu-stat-change-flat",
        _ => "pu-stat-change",
    }
}

/// The labels of the emphasised points in the order of the points, joined by " · ". Points
/// without a label are left out.
fn emphasis_line(points: &[ChartPoint]) -> String {
    points
        .iter()
        .filter(|p| p.emphasis && !p.label.is_empty())
        .map(|p| p.label.as_str())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// A line chart. `summary` is the text alternative (read aloud once; the label text is hidden from
/// screen readers). The svg draws only marks: grid lines, line, dots and rings. All text is page
/// text that wraps at any UI size: the high y label above the svg, the low y label, the x labels
/// (first left, last right) and the labels of emphasised points (joined by " · ") below it.
/// A single point is a dot without a line; no points draw nothing.
#[component]
pub fn LineChart(
    #[prop(into)] points: Signal<Vec<ChartPoint>>,
    #[prop(into)] summary: Signal<String>,
    #[prop(into)] x_labels: Signal<(String, String)>,
    #[prop(into)] y_labels: Signal<(String, String)>,
    #[prop(default = 180)] height: u32,
) -> impl IntoView {
    let plot = (height as f64).max(40.0);
    let view_box = format!("0 0 {VIEW_WIDTH} {plot}");
    let content = move || {
        let pts = points.get();
        if pts.is_empty() {
            return None;
        }
        let spots = layout(&pts, VIEW_WIDTH, plot);
        let top = plot * 0.1;
        let bottom = plot - top;
        let line = (spots.len() > 1).then(|| {
            let d = spots
                .iter()
                .map(|(x, y)| format!("{x:.1},{y:.1}"))
                .collect::<Vec<_>>()
                .join(" ");
            view! { <polyline class="pu-chart-line" points=d /> }
        });
        let marks = pts
            .iter()
            .zip(spots.iter())
            .map(|(p, &(x, y))| {
                if p.emphasis {
                    view! {
                        <circle class="pu-chart-dot" cx=x cy=y r="6" />
                        <circle class="pu-chart-ring" cx=x cy=y r="9" />
                    }
                    .into_any()
                } else {
                    view! { <circle class="pu-chart-dot" cx=x cy=y r="3" /> }.into_any()
                }
            })
            .collect_view();
        Some(view! {
            <g aria-hidden="true">
                <line class="pu-chart-grid" x1="0" x2=VIEW_WIDTH y1=top y2=top />
                <line class="pu-chart-grid" x1="0" x2=VIEW_WIDTH y1=bottom y2=bottom />
                {line}
                {marks}
            </g>
        })
    };
    let labels_above = move || {
        (!points.get().is_empty()).then(|| {
            view! { <div class="pu-chart-label" aria-hidden="true">{y_labels.get().1}</div> }
        })
    };
    let labels_below = move || {
        let pts = points.get();
        if pts.is_empty() {
            return None;
        }
        let (x_first, x_last) = x_labels.get();
        let emphasised = emphasis_line(&pts);
        let emphasised = (!emphasised.is_empty())
            .then(|| view! { <div class="pu-chart-label">{emphasised}</div> });
        Some(view! {
            <div class="pu-chart-label" aria-hidden="true">{y_labels.get().0}</div>
            <div class="pu-chart-axis" aria-hidden="true">
                <span>{x_first}</span>
                <span>{x_last}</span>
            </div>
            <div aria-hidden="true">{emphasised}</div>
        })
    };
    view! {
        <div class="pu-line-chart">
            {labels_above}
            <svg
                class="pu-chart"
                viewBox=view_box
                role="img"
                aria-label=move || summary.get()
            >
                {content}
            </svg>
            {labels_below}
        </div>
    }
}

/// A large value with a label and an optional change. The change text gets an arrow for the trend;
/// a decrease uses the muted color, never the danger color. Two stats fit side by side in a `Row`.
#[component]
pub fn Stat(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] label: String,
    #[prop(optional, into)] change: Option<Signal<String>>,
    #[prop(optional, into)] trend: Option<Signal<Trend>>,
) -> impl IntoView {
    let change_view = change.map(|change| {
        view! {
            <div
                class=move || change_class(trend.map(|t| t.get()))
                data-trend=move || match trend.map(|t| t.get()) {
                    Some(Trend::Up) => "up",
                    Some(Trend::Down) => "down",
                    Some(Trend::Flat) => "flat",
                    None => "none",
                }
            >
                {move || change_text(trend.map(|t| t.get()), &change.get())}
            </div>
        }
    });
    view! {
        <div class="pu-stat">
            <div class="pu-stat-value">{move || value.get()}</div>
            <div class="pu-stat-label">{label}</div>
            {change_view}
        </div>
    }
}

/// `Stat`s side by side in columns of equal width, which wrap when they do not fit.
#[component]
pub fn StatRow(children: Children) -> impl IntoView {
    view! { <div class="pu-stat-row">{children()}</div> }
}

/// Room under the base line of a `BarChart` for the triangle that marks the selected column.
const MARK_BAND: f64 = 10.0;

/// One item of a `BarList`: the label left, `value_label` right, a bar sized by `value`.
#[derive(Clone, Debug, PartialEq)]
pub struct BarItem {
    pub label: String,
    pub value: f64,
    pub value_label: String,
}

/// One column of a `BarChart`. `selected` is solid with a triangle, `partial` has a dashed outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub value: f64,
    pub selected: bool,
    pub partial: bool,
}

/// Width of a bar in percent of its track: `value / max`, 0 for a list without a positive maximum.
pub fn bar_width_percent(value: f64, max: f64) -> f64 {
    if max > 0.0 && value > 0.0 {
        (value / max * 100.0).min(100.0)
    } else {
        0.0
    }
}

/// Columns as `(x, y, w, h)` in a `width` x `height` box, y down. The scale starts at 0: the highest
/// value reaches the 10 % top padding, a value of 0 has height 0 on the base line (`y = height`).
/// Columns are equally wide with gaps; all 0 values do not divide by zero.
pub fn bar_layout(values: &[f64], width: f64, height: f64) -> Vec<(f64, f64, f64, f64)> {
    if values.is_empty() {
        return Vec::new();
    }
    let max = values.iter().cloned().fold(0.0, f64::max);
    let pitch = (width - 2.0 * PAD_X) / values.len() as f64;
    let col = pitch * 0.7;
    let top = height * 0.1;
    values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let h = if max > 0.0 && v > 0.0 {
                v / max * (height - top)
            } else {
                0.0
            };
            let x = PAD_X + i as f64 * pitch + (pitch - col) / 2.0;
            (x, height - h, col, h)
        })
        .collect()
}

/// Tap targets as `(x, w)`: one per column, as wide as the column pitch, touching without gaps.
pub fn bar_targets(count: usize, width: f64) -> Vec<(f64, f64)> {
    if count == 0 {
        return Vec::new();
    }
    let pitch = (width - 2.0 * PAD_X) / count as f64;
    (0..count)
        .map(|i| (PAD_X + i as f64 * pitch, pitch))
        .collect()
}

/// Labelled horizontal bars, one line per item. `summary` is visually hidden text for screen
/// readers. No items render nothing.
#[component]
pub fn BarList(
    #[prop(into)] items: Signal<Vec<BarItem>>,
    #[prop(into)] summary: String,
) -> impl IntoView {
    move || {
        let list = items.get();
        if list.is_empty() {
            return None;
        }
        let max = list.iter().map(|i| i.value).fold(0.0, f64::max);
        let rows = list
            .into_iter()
            .map(|item| {
                let width = format!("width: {:.1}%", bar_width_percent(item.value, max));
                let fill = (item.value > 0.0).then(|| {
                    view! { <div class="pu-bar-fill" style=width></div> }
                });
                view! {
                    <div class="pu-bar-item" role="listitem">
                        <div class="pu-bar-line">
                            <span class="pu-bar-label">{item.label}</span>
                            <span class="pu-bar-value">{item.value_label}</span>
                        </div>
                        <div class="pu-bar-track" aria-hidden="true">{fill}</div>
                    </div>
                }
            })
            .collect_view();
        Some(view! {
            <div class="pu-bar-list" role="list">
                <span class="pu-chart-hidden">{summary.clone()}</span>
                {rows}
            </div>
        })
    }
}

/// A small column chart from a zero base line. Caption above and the two x labels below are HTML
/// so they wrap. With `on_select` each column has an invisible tap target (hidden from screen
/// readers) that reports its index; without it a tap does nothing.
#[component]
pub fn BarChart(
    #[prop(into)] bars: Signal<Vec<Bar>>,
    #[prop(into)] caption: Signal<String>,
    #[prop(into)] x_labels: Signal<(String, String)>,
    #[prop(into)] summary: Signal<String>,
    #[prop(default = 120)] height: u32,
    #[prop(optional)] on_select: Option<Callback<usize>>,
    /// A short text on top of each column, none for an empty one. Keep it to four characters.
    #[prop(optional, into)]
    values: Option<Signal<Vec<String>>>,
) -> impl IntoView {
    let total = height as f64 + MARK_BAND;
    let plot = height as f64;
    let view_box = format!("0 0 {VIEW_WIDTH} {total}");
    let marks = move || {
        let list = bars.get();
        let values: Vec<f64> = list.iter().map(|b| b.value).collect();
        let cols = bar_layout(&values, VIEW_WIDTH, plot);
        let drawn = list
            .iter()
            .zip(cols.iter())
            .map(|(bar, &(x, y, w, h))| {
                if h <= 0.0 {
                    view! { <rect class="pu-bar-mark" x=x y=plot - 2.0 width=w height="2" /> }
                        .into_any()
                } else {
                    let mut class = String::from("pu-bar-col");
                    if bar.selected {
                        class.push_str(" pu-bar-col-selected");
                    }
                    if bar.partial {
                        class.push_str(" pu-bar-col-partial");
                    }
                    view! { <rect class=class x=x y=y width=w height=h rx="2" /> }.into_any()
                }
            })
            .collect_view();
        let triangles = list
            .iter()
            .zip(cols.iter())
            .filter(|(bar, _)| bar.selected)
            .map(|(_, &(x, _, w, _))| {
                let cx = x + w / 2.0;
                let points = format!(
                    "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
                    cx - 5.0,
                    plot + 9.0,
                    cx + 5.0,
                    plot + 9.0,
                    cx,
                    plot + 3.0
                );
                view! { <polygon class="pu-bar-mark" points=points /> }
            })
            .collect_view();
        let hits = on_select.map(|cb| {
            bar_targets(list.len(), VIEW_WIDTH)
                .into_iter()
                .enumerate()
                .map(|(i, (x, w))| {
                    view! {
                        <rect
                            class="pu-bar-hit"
                            x=x
                            y="0"
                            width=w
                            height=plot
                            aria-hidden="true"
                            on:click=move |_| cb.run(i)
                        />
                    }
                })
                .collect_view()
        });
        view! {
            <g aria-hidden="true">
                <line class="pu-bar-base" x1="0" x2=VIEW_WIDTH y1=plot y2=plot />
                {drawn}
                {triangles}
            </g>
            {hits}
        }
    };
    let numbers = move || {
        let texts = values?.get();
        let list: Vec<f64> = bars.get().iter().map(|b| b.value).collect();
        let cols = bar_layout(&list, VIEW_WIDTH, plot);
        Some(
            cols.into_iter()
                .zip(texts)
                .filter(|((_, _, _, h), _)| *h > 0.0)
                .map(|((x, y, w, _), text)| {
                    let style = format!(
                        "left: {:.2}%; bottom: {:.2}%",
                        (x + w / 2.0) / VIEW_WIDTH * 100.0,
                        (total - y) / total * 100.0
                    );
                    view! { <span class="pu-bar-number" style=style aria-hidden="true">{text}</span> }
                })
                .collect_view(),
        )
    };
    view! {
        <div class="pu-bar-chart">
            <div class="pu-bar-caption">{move || caption.get()}</div>
            <div class="pu-bar-plot">
                <svg
                    class="pu-chart"
                    viewBox=view_box
                    role="img"
                    aria-label=move || summary.get()
                >
                    {marks}
                </svg>
                {numbers}
            </div>
            <div class="pu-bar-axis" aria-hidden="true">
                <span>{move || x_labels.get().0}</span>
                <span>{move || x_labels.get().1}</span>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: f64, y: f64) -> ChartPoint {
        ChartPoint {
            x,
            y,
            label: String::new(),
            emphasis: false,
        }
    }

    #[test]
    fn layout_keeps_points_in_the_box_with_padding() {
        let pts = [
            pt(1.0, 50.0),
            pt(2.0, 60.0),
            pt(3.0, 55.0),
            pt(4.0, 80.0),
            pt(5.0, 70.0),
        ];
        let out = layout(&pts, 358.0, 100.0);
        assert_eq!(out.len(), 5);
        for (x, y) in &out {
            assert!((0.0..=358.0).contains(x) && (0.0..=100.0).contains(y));
        }
        // lowest value near the bottom padding, highest near the top padding
        assert!((out[0].1 - 90.0).abs() < 1e-9);
        assert!((out[3].1 - 10.0).abs() < 1e-9);
        assert!(out[0].0 < out[4].0);
    }

    #[test]
    fn layout_with_equal_values_does_not_divide_by_zero() {
        let pts = [pt(1.0, 7.0), pt(2.0, 7.0), pt(3.0, 7.0)];
        let out = layout(&pts, 358.0, 100.0);
        assert!(
            out.iter()
                .all(|(x, y)| x.is_finite() && (*y - 50.0).abs() < 1e-9)
        );
        let single = layout(&[pt(5.0, 5.0)], 358.0, 100.0);
        assert!(single[0].0.is_finite() && (single[0].1 - 50.0).abs() < 1e-9);
        assert!(layout(&[], 358.0, 100.0).is_empty());
    }

    #[test]
    fn emphasised_labels_are_joined_in_point_order() {
        let mut best = pt(1.0, 80.0);
        best.emphasis = true;
        best.label = "Best 80 kg".into();
        let mut newest = pt(3.0, 77.5);
        newest.emphasis = true;
        newest.label = "77.5 kg".into();
        let plain = pt(2.0, 60.0);
        assert_eq!(
            emphasis_line(&[best.clone(), plain, newest]),
            "Best 80 kg · 77.5 kg"
        );
        assert_eq!(emphasis_line(&[pt(1.0, 1.0)]), "");
        assert_eq!(emphasis_line(&[]), "");
    }

    #[test]
    fn line_chart_svg_has_no_text_element() {
        let source = include_str!("chart.rs");
        let code = source.split("#[cfg(test)]").next().unwrap();
        assert!(!code.contains(concat!("<te", "xt")));
        assert!(!CSS.contains(".pu-chart-text"));
        assert!(!CSS.contains(".pu-chart-point-label"));
    }

    #[test]
    fn down_trend_text_starts_with_arrow_and_is_muted() {
        assert_eq!(change_text(Some(Trend::Down), "2 kg"), "↓ 2 kg");
        assert_eq!(change_text(Some(Trend::Up), "2 kg"), "↑ 2 kg");
        assert_eq!(change_text(Some(Trend::Flat), "0"), "→ 0");
        assert_eq!(change_text(None, "x"), "x");
        assert!(change_class(Some(Trend::Down)).contains("pu-stat-change-down"));
        assert!(CSS.contains(".pu-stat-change-down"));
        assert!(!CSS.contains("--pu-danger"));
    }

    #[test]
    fn bar_layout_fits_with_equal_widths_and_zero_is_flat() {
        let values = [3.0, 0.0, 5.0, 8.0, 2.0, 4.0, 6.0, 1.0, 7.0, 3.0, 5.0, 2.0];
        let out = bar_layout(&values, 358.0, 100.0);
        assert_eq!(out.len(), 12);
        for &(x, y, w, h) in &out {
            assert!(x >= 0.0 && x + w <= 358.0 && y >= 0.0 && y + h <= 100.0 + 1e-9);
            assert!((w - out[0].2).abs() < 1e-9);
        }
        assert!((out[3].1 - 10.0).abs() < 1e-9);
        assert_eq!(out[1].3, 0.0);
        assert!((out[1].1 - 100.0).abs() < 1e-9);
    }

    #[test]
    fn bar_layout_with_all_zero_does_not_divide_by_zero() {
        let out = bar_layout(&[0.0, 0.0, 0.0], 358.0, 100.0);
        assert!(
            out.iter()
                .all(|&(x, y, w, h)| [x, y, w, h].iter().all(|v| v.is_finite()) && h == 0.0)
        );
        assert!(bar_layout(&[], 358.0, 100.0).is_empty());
    }

    #[test]
    fn bar_list_widths_follow_the_maximum() {
        assert_eq!(bar_width_percent(8.0, 8.0), 100.0);
        assert_eq!(bar_width_percent(6.0, 8.0), 75.0);
        assert_eq!(bar_width_percent(4.0, 8.0), 50.0);
        assert_eq!(bar_width_percent(0.0, 0.0), 0.0);
        assert!(CSS.contains("min-width: 4px"));
    }

    #[test]
    fn bar_targets_touch_without_gaps_or_overlap() {
        let t = bar_targets(12, 358.0);
        assert_eq!(t.len(), 12);
        for pair in t.windows(2) {
            assert!((pair[0].0 + pair[0].1 - pair[1].0).abs() < 1e-9);
        }
        let last = t.last().unwrap();
        assert!(last.0 + last.1 <= 358.0 + 1e-9);
        assert!(bar_targets(0, 358.0).is_empty());
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("chart.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
