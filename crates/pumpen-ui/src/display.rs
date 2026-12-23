//! Calendar grid, data table and previous/next step control. Generic, no domain words (ADR 0010).
//! Colors and sizes come from the tokens in `layout.rs`; every size is in `rem`, so the grid, the
//! table and the control grow with the UI scale.

use leptos::prelude::*;

use crate::icon::{Icon, IconName, IconSize};

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-cal-wrap {
  container-type: inline-size;
  width: 100%;
}
.pu-cal {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  width: 100%;
  color: var(--pu-fg);
}
.pu-cal-head {
  padding: var(--pu-space-1) 0;
  text-align: center;
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
  overflow-wrap: anywhere;
}
.pu-cal-cell {
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 0;
  min-height: var(--pu-touch);
  margin: 0;
  padding: 0;
  border: 0;
  background: none;
  color: inherit;
  font: inherit;
  font-size: min(var(--pu-text-body), 6.5cqw);
  font-variant-numeric: tabular-nums;
}
button.pu-cal-cell {
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-cal-day {
  display: flex;
  align-items: center;
  justify-content: center;
  box-sizing: border-box;
  width: min(2.25rem, 100%);
  aspect-ratio: 1;
  border-radius: 50%;
  border: 2px solid transparent;
}
.pu-cal-cell-muted {
  color: var(--pu-muted);
}
.pu-cal-cell-marked .pu-cal-day {
  background: var(--pu-accent);
  color: var(--pu-accent-fg);
  font-weight: 700;
}
.pu-cal-cell-ring .pu-cal-day {
  border-color: var(--pu-accent);
}
button.pu-cal-cell:active .pu-cal-day {
  box-shadow: inset 0 0 0 2px var(--pu-accent);
}
button.pu-cal-cell:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: -3px;
}
.pu-table-wrap {
  container-type: inline-size;
  width: 100%;
  font-size: 1rem;
  color: var(--pu-fg);
}
.pu-table {
  width: 100%;
  border-collapse: collapse;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
}
.pu-table-caption {
  padding-bottom: var(--pu-space-2);
  text-align: left;
  font-size: var(--pu-text-caption);
  color: var(--pu-muted);
}
.pu-table th,
.pu-table td {
  padding: var(--pu-space-2) var(--pu-space-2);
  text-align: left;
  vertical-align: baseline;
  overflow-wrap: break-word;
}
.pu-table th {
  font-size: var(--pu-text-caption);
  font-weight: 700;
  color: var(--pu-muted);
  border-bottom: 2px solid var(--pu-border);
}
.pu-table td {
  border-bottom: 1px solid var(--pu-border);
}
.pu-table .pu-table-num {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
.pu-table-row-button {
  min-height: var(--pu-touch);
  margin: 0;
  padding: 0;
  border: 0;
  background: none;
  color: var(--pu-accent-text);
  font: inherit;
  font-weight: 700;
  text-align: left;
  text-decoration: underline;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-table-row-button:active {
  box-shadow: inset 0 0 0 2px var(--pu-accent);
}
.pu-table-row-button:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: 2px;
}
@container (max-width: 22em) {
  .pu-table,
  .pu-table tbody,
  .pu-table tr,
  .pu-table td {
    display: block;
  }
  .pu-table thead {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .pu-table tr {
    padding: var(--pu-space-2) 0;
    border-bottom: 1px solid var(--pu-border);
  }
  .pu-table td {
    display: inline;
    padding: 0 var(--pu-space-3) 0 0;
    border: 0;
    text-align: left;
  }
  .pu-table td:first-child {
    display: block;
    padding: 0 0 var(--pu-space-1) 0;
    font-weight: 700;
  }
  .pu-table td:not(:first-child)::before {
    content: attr(data-title) ": ";
    color: var(--pu-muted);
  }
}
.pu-setlist {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
  list-style: none;
  color: var(--pu-fg);
}
.pu-setlist > li + li {
  box-shadow: 0 -1px 0 var(--pu-border);
}
.pu-setrow {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: var(--pu-gap-s) var(--pu-space-3);
  width: 100%;
  min-height: var(--pu-touch);
  margin: 0;
  padding: var(--pu-space-2);
  border: 0;
  border-radius: var(--pu-radius-s);
  background: transparent;
  color: inherit;
  font: inherit;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  text-align: left;
  font-variant-numeric: tabular-nums;
}
button.pu-setrow {
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
button.pu-setrow:active {
  background: var(--pu-accent-tint);
}
button.pu-setrow:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: -3px;
}
.pu-setrow-mark {
  flex: none;
  box-sizing: border-box;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 2rem;
  height: 2rem;
  border: 2px solid var(--pu-outline);
  border-radius: 50%;
  font-size: var(--pu-text-caption);
  line-height: 1;
}
.pu-setrow-done .pu-setrow-mark {
  border-color: var(--pu-success);
  background: var(--pu-success);
  color: var(--pu-success-fg);
  font-weight: 700;
}
.pu-setrow-current .pu-setrow-mark {
  border: 3px solid var(--pu-accent-text);
  color: var(--pu-accent-text);
  font-weight: 700;
}
.pu-setrow-current {
  font-weight: 700;
}
.pu-setrow-text {
  display: flex;
  flex: 1 1 auto;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: baseline;
  gap: 0 var(--pu-space-3);
  min-width: 0;
}
.pu-setrow-detail {
  margin-left: auto;
  font-size: var(--pu-text-caption);
  font-weight: 400;
  color: var(--pu-muted);
}
.pu-week {
  container-type: inline-size;
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  width: 100%;
  color: var(--pu-fg);
  text-align: center;
  font-variant-numeric: tabular-nums;
}
.pu-week-day {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--pu-space-1);
  min-width: 0;
}
.pu-week-letter {
  font-size: min(var(--pu-text-caption), 7cqw);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-week-mark {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  justify-content: center;
  width: min(2.375rem, 90%);
  aspect-ratio: 1;
  border: 2px solid var(--pu-border);
  border-radius: 50%;
  font-size: min(var(--pu-text-caption), 6cqw);
}
.pu-week-today .pu-week-mark {
  border: 3px solid var(--pu-accent-text);
}
.pu-week-today .pu-week-letter {
  color: var(--pu-fg);
  font-weight: 700;
}
.pu-week-done .pu-week-mark {
  border-color: var(--pu-success);
  background: var(--pu-success);
  color: var(--pu-success-fg);
  font-weight: 700;
}
.pu-week-done.pu-week-today .pu-week-mark {
  border-color: var(--pu-accent-text);
}
.pu-step-wrap {
  container-type: inline-size;
  width: 100%;
  font-size: 1rem;
}
.pu-step {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--pu-gap-s);
  color: var(--pu-fg);
}
.pu-step-button {
  flex: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: max(44px, var(--pu-touch));
  min-height: max(44px, var(--pu-touch));
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: var(--pu-radius-s);
  background: var(--pu-surface);
  color: var(--pu-fg);
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-step-button:active:not(:disabled) {
  background: var(--pu-surface-raised);
  box-shadow: inset 0 0 0 2px var(--pu-accent);
}
.pu-step-button:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: 2px;
}
.pu-step-button:disabled {
  color: var(--pu-muted);
  opacity: 0.4;
  cursor: default;
}
.pu-step-label {
  flex: 1 1 0;
  min-width: 0;
  text-align: center;
  font-size: var(--pu-text-body);
  line-height: var(--pu-leading-body);
  font-weight: 700;
  overflow-wrap: break-word;
}
@container (max-width: 22em) {
  .pu-step {
    flex-wrap: wrap;
  }
  .pu-step-label {
    flex: 1 1 100%;
    order: -1;
  }
}
"##;

/// One day of a `WeekStrip`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WeekDay {
    /// The short name above the circle, one or two letters.
    pub letter: String,
    /// The number of the day.
    pub number: String,
    /// Filled, with a check mark in place of the number.
    pub done: bool,
    /// Outlined as the current day.
    pub today: bool,
}

fn week_day_class(day: &WeekDay) -> &'static str {
    match (day.done, day.today) {
        (true, true) => "pu-week-day pu-week-done pu-week-today",
        (true, false) => "pu-week-day pu-week-done",
        (false, true) => "pu-week-day pu-week-today",
        (false, false) => "pu-week-day",
    }
}

/// Seven days in a row. The whole strip is one image for assistive technology, read as `label`.
#[component]
pub fn WeekStrip(
    #[prop(into)] days: Signal<Vec<WeekDay>>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let items = move || {
        days.get()
            .into_iter()
            .map(|day| {
                let class = week_day_class(&day);
                let mark = if day.done {
                    "\u{2713}".to_string()
                } else {
                    day.number
                };
                view! {
                    <div class=class aria-hidden="true">
                        <span class="pu-week-letter">{day.letter}</span>
                        <span class="pu-week-mark">{mark}</span>
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <div class="pu-week" role="img" aria-label=move || label.get()>
            {items}
        </div>
    }
}

/// The mark at the start of a `SetList` row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SetMark {
    /// Filled, with a check mark.
    Done,
    /// The one in progress: a thick ring.
    Current,
    /// Not reached yet.
    #[default]
    Open,
}

impl SetMark {
    fn class(self) -> &'static str {
        match self {
            SetMark::Done => "pu-setrow pu-setrow-done",
            SetMark::Current => "pu-setrow pu-setrow-current",
            SetMark::Open => "pu-setrow pu-setrow-open",
        }
    }

    /// What the mark shows: a check mark, or the row's number counted from 1.
    fn glyph(self, index: usize) -> String {
        match self {
            SetMark::Done => "\u{2713}".to_string(),
            _ => (index + 1).to_string(),
        }
    }

    fn name(self) -> &'static str {
        match self {
            SetMark::Done => "Done",
            SetMark::Current => "Current",
            SetMark::Open => "Open",
        }
    }
}

/// One row of a `SetList`: the main `text` and a quiet `detail` on the right. With `on_press`
/// the whole row is a button.
#[derive(Clone, Debug, Default)]
pub struct SetRow {
    pub mark: SetMark,
    pub text: String,
    pub detail: String,
    pub on_press: Option<Callback<()>>,
}

/// Numbered rows of steps with what is done, current and open.
#[component]
pub fn SetList(#[prop(into)] rows: Signal<Vec<SetRow>>) -> impl IntoView {
    let items = move || {
        rows.get()
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                let mark = row.mark;
                let current = (mark == SetMark::Current).then_some("step");
                let content = view! {
                    <span class="pu-setrow-mark" role="img" aria-label=mark.name()>
                        {mark.glyph(index)}
                    </span>
                    <span class="pu-setrow-text">
                        <span>{row.text}</span>
                        <span class="pu-setrow-detail">{row.detail}</span>
                    </span>
                };
                let line = match row.on_press {
                    Some(on_press) => view! {
                        <button
                            type="button"
                            class=mark.class()
                            aria-current=current
                            on:click=move |_| on_press.run(())
                        >
                            {content}
                        </button>
                    }
                    .into_any(),
                    None => view! {
                        <div class=mark.class() aria-current=current>{content}</div>
                    }
                    .into_any(),
                };
                view! { <li>{line}</li> }
            })
            .collect_view()
    };
    view! { <ul class="pu-setlist">{items}</ul> }
}

/// Days per row of a `CalendarGrid`.
const WEEK: usize = 7;

/// One cell of a `CalendarGrid`. `marked` is a filled circle with bold text, `ring` an outline,
/// `muted` muted text; `label` is the `aria-label`. With `on_press` the cell is a button.
#[derive(Clone, Debug, Default)]
pub struct CalendarCell {
    pub text: String,
    pub marked: bool,
    pub ring: bool,
    pub muted: bool,
    pub label: String,
    pub on_press: Option<Callback<()>>,
}

/// One column of a `Table`. Numeric columns are right-aligned with tabular numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableColumn {
    pub title: String,
    pub numeric: bool,
}

/// Number of grid rows for `count` cells, 7 per row.
pub fn grid_rows(count: usize) -> usize {
    count.div_ceil(WEEK)
}

/// Whether the cell is drawn as a button: only a cell with `on_press`.
pub fn cell_is_button(cell: &CalendarCell) -> bool {
    cell.on_press.is_some()
}

fn cell_class(cell: &CalendarCell) -> String {
    let mut class = String::from("pu-cal-cell");
    if cell.marked {
        class.push_str(" pu-cal-cell-marked");
    }
    if cell.ring {
        class.push_str(" pu-cal-cell-ring");
    }
    if cell.muted {
        class.push_str(" pu-cal-cell-muted");
    }
    class
}

/// The class of a table cell: numeric columns are right-aligned.
fn table_cell_class(numeric: bool) -> &'static str {
    if numeric { "pu-table-num" } else { "" }
}

/// A row padded with empty cells (or cut) to exactly `columns` cells.
fn padded_row(row: &[String], columns: usize) -> Vec<String> {
    (0..columns)
        .map(|i| row.get(i).cloned().unwrap_or_default())
        .collect()
}

/// A grid of days: `header` has the 7 short weekday names, `cells` fill the rows, 7 per row. A
/// marked cell is a filled circle, a ring cell an outline, so they differ without color.
#[component]
pub fn CalendarGrid(
    header: Vec<String>,
    #[prop(into)] cells: Signal<Vec<CalendarCell>>,
) -> impl IntoView {
    let heads = header
        .into_iter()
        .map(|name| view! { <div class="pu-cal-head" aria-hidden="true">{name}</div> })
        .collect_view();
    let body = move || {
        cells
            .get()
            .into_iter()
            .map(|cell| {
                let class = cell_class(&cell);
                let label = cell.label.clone();
                let day = view! { <span class="pu-cal-day">{cell.text.clone()}</span> };
                match cell.on_press {
                    Some(on_press) => view! {
                        <button
                            type="button"
                            class=class
                            aria-label=label
                            on:click=move |_| on_press.run(())
                        >
                            {day}
                        </button>
                    }
                    .into_any(),
                    None => view! {
                        <div class=class role="img" aria-label=label>{day}</div>
                    }
                    .into_any(),
                }
            })
            .collect_view()
    };
    view! {
        <div class="pu-cal-wrap">
            <div class="pu-cal" data-rows=move || grid_rows(cells.get().len())>
                {heads}
                {body}
            </div>
        </div>
    }
}

/// A data table with a header row. In a container narrower than about 22 em each row reflows to a
/// block: the first cell on its own line, the others inline with their column title in front.
/// With `on_row` the first cell of each row is a button that reports the row index.
#[component]
pub fn Table(
    columns: Vec<TableColumn>,
    #[prop(into)] rows: Signal<Vec<Vec<String>>>,
    #[prop(optional, into)] caption: Option<String>,
    #[prop(optional)] on_row: Option<Callback<usize>>,
) -> impl IntoView {
    let head = columns
        .iter()
        .map(|c| {
            view! {
                <th scope="col" class=table_cell_class(c.numeric)>{c.title.clone()}</th>
            }
        })
        .collect_view();
    let caption = caption.map(|text| view! { <caption class="pu-table-caption">{text}</caption> });
    let body = move || {
        rows.get()
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                let cells = padded_row(&row, columns.len())
                    .into_iter()
                    .zip(columns.iter())
                    .enumerate()
                    .map(|(i, (text, column))| {
                        let content = match on_row {
                            Some(cb) if i == 0 => view! {
                                <button
                                    type="button"
                                    class="pu-table-row-button"
                                    on:click=move |_| cb.run(index)
                                >
                                    {text}
                                </button>
                            }
                            .into_any(),
                            _ => text.into_any(),
                        };
                        view! {
                            <td
                                class=table_cell_class(column.numeric)
                                data-title=column.title.clone()
                            >
                                {content}
                            </td>
                        }
                    })
                    .collect_view();
                view! { <tr>{cells}</tr> }
            })
            .collect_view()
    };
    view! {
        <div class="pu-table-wrap">
            <table class="pu-table">
                {caption}
                <thead><tr>{head}</tr></thead>
                <tbody>{body}</tbody>
            </table>
        </div>
    }
}

/// A "previous / label / next" control. The label is centred and wraps; a button that is not
/// allowed is disabled and muted.
#[component]
pub fn StepNav(
    #[prop(into)] label: Signal<String>,
    on_prev: Callback<()>,
    on_next: Callback<()>,
    #[prop(into)] can_prev: Signal<bool>,
    #[prop(into)] can_next: Signal<bool>,
) -> impl IntoView {
    view! {
        <div class="pu-step-wrap"><div class="pu-step">
            <button
                type="button"
                class="pu-step-button"
                aria-label="Previous"
                disabled=move || !can_prev.get()
                on:click=move |_| on_prev.run(())
            >
                <Icon name=IconName::Back size=IconSize::Medium />
            </button>
            <div class="pu-step-label" aria-live="polite">{move || label.get()}</div>
            <button
                type="button"
                class="pu-step-button"
                aria-label="Next"
                disabled=move || !can_next.get()
                on:click=move |_| on_next.run(())
            >
                <Icon name=IconName::ChevronRight size=IconSize::Medium />
            </button>
        </div></div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_has_seven_cells_per_row() {
        assert_eq!(grid_rows(35), 5);
        assert_eq!(grid_rows(36), 6);
        assert_eq!(grid_rows(28), 4);
        assert_eq!(grid_rows(0), 0);
    }

    #[test]
    fn only_cells_with_a_press_callback_are_buttons() {
        let plain = CalendarCell::default();
        let pressable = CalendarCell {
            on_press: Some(Callback::new(|_| {})),
            ..CalendarCell::default()
        };
        assert!(!cell_is_button(&plain));
        assert!(cell_is_button(&pressable));
    }

    #[test]
    fn marked_and_ring_cells_get_their_own_classes() {
        let marked = CalendarCell {
            marked: true,
            ..CalendarCell::default()
        };
        let ring = CalendarCell {
            ring: true,
            muted: true,
            ..CalendarCell::default()
        };
        assert!(cell_class(&marked).contains("pu-cal-cell-marked"));
        let ring_class = cell_class(&ring);
        assert!(
            ring_class.contains("pu-cal-cell-ring") && ring_class.contains("pu-cal-cell-muted")
        );
        assert_eq!(cell_class(&CalendarCell::default()), "pu-cal-cell");
    }

    #[test]
    fn table_rows_are_padded_and_numbers_aligned() {
        let row = vec!["a".to_string()];
        assert_eq!(padded_row(&row, 3), vec!["a", "", ""]);
        assert_eq!(
            padded_row(&["a".into(), "b".into(), "c".into()], 2),
            vec!["a", "b"]
        );
        assert_eq!(table_cell_class(true), "pu-table-num");
        assert_eq!(table_cell_class(false), "");
        assert!(CSS.contains("@container (max-width: 22em)"));
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("display.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "person", "exercise"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }

    #[test]
    fn week_days_show_done_and_today_apart() {
        let day = |done, today| WeekDay {
            done,
            today,
            ..WeekDay::default()
        };
        assert_eq!(week_day_class(&day(false, false)), "pu-week-day");
        assert!(week_day_class(&day(true, false)).contains("pu-week-done"));
        assert!(week_day_class(&day(false, true)).contains("pu-week-today"));
        let both = week_day_class(&day(true, true));
        assert!(both.contains("pu-week-done") && both.contains("pu-week-today"));
        assert!(CSS.contains("repeat(7, minmax(0, 1fr))"));
    }

    #[test]
    fn set_marks_show_a_check_or_the_number() {
        assert_eq!(SetMark::Done.glyph(0), "\u{2713}");
        assert_eq!(SetMark::Current.glyph(1), "2");
        assert_eq!(SetMark::Open.glyph(2), "3");
        assert!(SetMark::Done.class().contains("pu-setrow-done"));
        assert!(CSS.contains(".pu-setrow {"));
    }
}
