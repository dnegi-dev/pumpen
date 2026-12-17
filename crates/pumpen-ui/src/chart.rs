//! Small line chart drawn as inline SVG, and a stat with a large value and a change.
//! Generic, no domain words (ADR 0010). Colors come from the tokens in `layout.rs`.

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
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
.pu-chart-text {
  fill: var(--pu-muted);
  font-family: var(--pu-font);
  font-size: var(--pu-text-caption);
}
.pu-chart-point-label {
  fill: var(--pu-fg);
  font-family: var(--pu-font);
  font-size: var(--pu-text-caption);
  font-weight: 700;
  paint-order: stroke;
  stroke: var(--pu-surface);
  stroke-width: 3px;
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
"##;

/// Width of the chart's drawing box in SVG units; the svg scales to its container.
const VIEW_WIDTH: f64 = 358.0;
/// Space under the plot for the x labels.
const LABEL_BAND: f64 = 24.0;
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

/// Where an emphasised label goes: anchor and position, kept inside the box.
fn label_spot(x: f64, y: f64, plot_height: f64) -> (&'static str, f64, f64) {
    let (anchor, lx) = if x > VIEW_WIDTH / 2.0 {
        ("end", x - 10.0)
    } else {
        ("start", x + 10.0)
    };
    let ly = if y < 24.0 {
        (y + 22.0).min(plot_height)
    } else {
        y - 10.0
    };
    (anchor, lx, ly)
}

/// A line chart. `summary` is the text alternative (read aloud, the marks are hidden from it).
/// `x_labels` are (first, last) under the plot, `y_labels` are (low, high) on the two grid lines.
/// A single point is a dot without a line; no points draw nothing.
#[component]
pub fn LineChart(
    #[prop(into)] points: Signal<Vec<ChartPoint>>,
    #[prop(into)] summary: Signal<String>,
    #[prop(into)] x_labels: Signal<(String, String)>,
    #[prop(into)] y_labels: Signal<(String, String)>,
    #[prop(default = 180)] height: u32,
) -> impl IntoView {
    let total = height as f64;
    let plot = (total - LABEL_BAND).max(40.0);
    let view_box = format!("0 0 {VIEW_WIDTH} {height}");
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
                    let (anchor, lx, ly) = label_spot(x, y, plot);
                    view! {
                        <circle class="pu-chart-dot" cx=x cy=y r="6" />
                        <circle class="pu-chart-ring" cx=x cy=y r="9" />
                        <text class="pu-chart-point-label" x=lx y=ly text-anchor=anchor>
                            {p.label.clone()}
                        </text>
                    }
                    .into_any()
                } else {
                    view! { <circle class="pu-chart-dot" cx=x cy=y r="3" /> }.into_any()
                }
            })
            .collect_view();
        let (x_first, x_last) = x_labels.get();
        let (y_low, y_high) = y_labels.get();
        Some(view! {
            <g aria-hidden="true">
                <line class="pu-chart-grid" x1="0" x2=VIEW_WIDTH y1=top y2=top />
                <line class="pu-chart-grid" x1="0" x2=VIEW_WIDTH y1=bottom y2=bottom />
                <text class="pu-chart-text" x="0" y=top - 4.0>{y_high}</text>
                <text class="pu-chart-text" x="0" y=bottom - 4.0>{y_low}</text>
                <text class="pu-chart-text" x="0" y=total - 4.0>{x_first}</text>
                <text class="pu-chart-text" x=VIEW_WIDTH y=total - 4.0 text-anchor="end">
                    {x_last}
                </text>
                {line}
                {marks}
            </g>
        })
    };
    view! {
        <svg
            class="pu-chart"
            viewBox=view_box
            role="img"
            aria-label=move || summary.get()
        >
            {content}
        </svg>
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
    fn emphasis_label_stays_inside_the_box() {
        let (anchor, x, _) = label_spot(340.0, 100.0, 156.0);
        assert_eq!(anchor, "end");
        assert!(x < 340.0);
        let (anchor, x, y) = label_spot(10.0, 5.0, 156.0);
        assert_eq!(anchor, "start");
        assert!(x > 10.0 && y > 5.0 && y <= 156.0);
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
    fn module_has_no_domain_words() {
        let source = include_str!("chart.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }
}
