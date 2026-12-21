# 0256 – UI: progress ring and segment bar

| Field | Value |
| --- | --- |
| Issue | #256 |
| Related | [0253 design](0253-workout-experience-design.md#components-pumpen-ui), [0221](0221-backup-reminder-and-font-sizes.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

Screens can show how much of a time is used up as a ring with words in its centre, and how far through a list of steps someone is as a row of segments, both readable without color and at every UI size.

## Context

`pumpen-ui/src/feedback.rs` has `Banner`, `Dialog`, `DialogAction`, `Toast` and its `CSS` const, which `style.rs` already includes. There is no ring or step bar. `chart.rs` (line and bar charts) belongs to #233 and #249.

- **Dependencies:** none.
- **Files:** `pumpen-ui/src/feedback.rs` only (its `CSS` grows; `style.rs` and `lib.rs` need no change).

## Design

- **`ProgressRing`**: props `fraction: Signal<Option<f64>>` (clamped to 0.0 … 1.0; `None` draws only the track), `value: Signal<String>` (centre, `--pu-text-large`), `caption: Signal<String>` (under the value, small), `done: Signal<bool>` (full ring and "✓ " before the value), `label: Signal<String>` (`aria-label`). Inline SVG `viewBox="0 0 100 100"`, a track circle in `--pu-border` and an arc in `--pu-accent` drawn with `stroke-dasharray`, starting at 12 o'clock, clockwise. Diameter `min(9rem, 60vw)`; the text sits in HTML over the SVG so it wraps and scales. `role="img"`, not a live region.
- **`SegmentBar`**: props `segments: Signal<Vec<Segment>>` with `Segment { state: SegmentState }` and `SegmentState::{Done, Current, Open, Skipped}`, `label: Signal<String>` (`aria-label`). A row of equal segments with a small gap, at least 0.75 rem wide, height 1.5 rem. Done: filled with "✓"; Current: 3 px outline and raised by 0.25 rem; Open: 1 px outline; Skipped: 1 px dashed outline with "–". Above 12 segments the glyphs are hidden. The segments are `aria-hidden`; the container has `role="img"` and the label.
- A pure helper `ring_dash(fraction: Option<f64>) -> (f64, f64)` (the dash and gap of the arc) is unit-tested.
- No domain words; a test like `chart.rs`'s `module_has_no_domain_words` guards the file.

## Acceptance criteria

1. **Given** fraction 0.25, **when** `ring_dash` runs, **then** the arc is a quarter of the circumference; **given** `None`, **then** no arc; **given** 1.4, **then** a full arc. Check: test
2. **Given** a ring with value "1:06" and caption "left of 1:30" at 100 % and 200 % on a 390 px screen, **when** shown, **then** it fits the width and the text is inside the ring. Check: phone
3. **Given** `done` true, **when** shown in grayscale, **then** the "✓" and the full ring tell it apart from a running ring. Check: phone
4. **Given** 5 segments with states Done, Current, Open, Open, Skipped, **when** shown in grayscale, **then** each state is distinguishable. Check: phone
5. **Given** 15 segments, **when** shown at 390 px, **then** they fit in one row without glyphs. Check: phone
6. **Given** dark mode, **when** both show, **then** they use the tokens and stay readable. Check: phone
7. **Given** the module, **when** the domain-word test runs, **then** it passes. Check: test

## Out of scope

- Animation of the arc beyond a CSS transition.
- Tapping a segment.

## Deviations

- The ring's text sizes are capped by the ring width (`min(token, 20cqw)` / `min(token, 11cqw)`) so the value and caption stay inside the ring at 200 %.
- Segments have no 0.75 rem minimum width: with 15 segments at 200 % on 390 px they shrink to about 14 px so they stay in one row (at 100 % they are 20 px).
