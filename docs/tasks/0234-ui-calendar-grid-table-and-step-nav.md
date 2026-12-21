# 0234 – UI: calendar grid, table and step navigation

| Field | Value |
| --- | --- |
| Issue | #234 |
| Related | [0229 design](0229-tables-and-charts-design.md#components-in-pumpen-ui), [0221](0221-backup-reminder-and-font-sizes.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

Screens can show a month or week as a grid of days with marks, a small data table that stays readable at every font size, and a "previous / label / next" control to step through periods.

## Context

`pumpen-ui` has no table, no calendar and no stepper. Rows of data are drawn with `MenuGroup`/`MenuRow`, whose value is cut at 55 % of the width. The UI scale goes up to 200 % ([0221](0221-backup-reminder-and-font-sizes.md)).

- **Dependencies:** none.
- **Files:** `pumpen-ui/src/display.rs` (new), `pumpen-ui/src/lib.rs` (`pub mod display;`), `pumpen-ui/src/style.rs` (add `display::CSS`). No other file.

## Design

- **`CalendarGrid`**: props `header: Vec<String>` (7 short weekday names), `cells: Signal<Vec<CalendarCell>>` with `CalendarCell { text: String, marked: bool, ring: bool, muted: bool, label: String, on_press: Option<Callback<()>> }`. A 7-column grid as wide as the page; each cell at least 44 px high with its number centred. `marked`: filled circle (`--pu-accent`, text `--pu-on-accent` or the token used by primary buttons) and bold; `ring`: a 2 px outline; `muted`: muted text. A cell with `on_press` is a `button`, else plain; every cell has `aria-label` = `label`. Rows follow from the number of cells (7 per row).
- **`Table`**: props `columns: Vec<TableColumn>` with `TableColumn { title: String, numeric: bool }`, `rows: Signal<Vec<Vec<String>>>`, `caption: Option<String>`, `on_row: Option<Callback<usize>>`. A semantic `table` with `thead`; numeric columns right-aligned with tabular numbers; with `on_row` the first cell of each row is a button (at least 44 px high) that reports the row index. In a container narrower than about 22 em (a container query, assumption), each row reflows to a block: the first cell on its own line, the other cells inline, each prefixed by its column title. Missing cells render empty.
- **`StepNav`**: props `label: Signal<String>`, `on_prev`, `on_next: Callback<()>`, `can_prev`, `can_next: Signal<bool>`. A row: a previous button with a chevron icon, the label centred (wraps), a next button; buttons at least 44 × 44 px, `aria-label` "Previous" and "Next", disabled (and muted) when not allowed.
- No domain words; a test like `chart.rs`'s `module_has_no_domain_words` guards the file. Pure helpers (row count of the grid, which cells are buttons, the reflow class) have unit tests.

## Acceptance criteria

1. **Given** 35 cells, **when** the grid shows, **then** it has 5 rows of 7, cells at least 44 px high, and only cells with `on_press` are buttons. Check: test (helpers) and phone
2. **Given** a marked cell and a ring cell, **when** shown in grayscale, **then** both are distinguishable from plain cells. Check: phone
3. **Given** a 3-column table at 100 % on a 390 px screen, **when** shown, **then** it is a table with right-aligned numbers; **given** 200 %, **then** rows reflow with the column titles in front and nothing scrolls sideways. Check: phone
4. **Given** `on_row`, **when** the first cell of row 2 is tapped, **then** the callback gets 1. Check: phone
5. **Given** `can_next` false, **when** `StepNav` shows, **then** the next button is disabled and a tap does nothing. Check: phone
6. **Given** dark mode, **when** all three show, **then** they use the tokens and stay readable. Check: phone
7. **Given** the module, **when** the domain-word test runs, **then** it passes. Check: test

## Out of scope

- Sorting, scrolling or sticky table headers.
- Swiping the calendar between months.

## Deviations

- The day number of `CalendarGrid` shrinks with the grid width (`min(body size, 6.5cqw)`) and the day circle is capped at the cell width, so seven columns fit at 200 % on 390 px.
- `StepNav` puts the label on its own line above the buttons in a container narrower than 22 em.
- Calendar cells without `on_press` get `role="img"` so their `aria-label` is valid.
