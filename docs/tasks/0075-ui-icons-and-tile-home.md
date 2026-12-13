# 0075 – Icons: generic Icon component and a tile-based Home

| Field | Value |
| --- | --- |
| Issue | #75 |
| Related | [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) |

## Goal

Home shows its entries as large icon tiles that are easy to hit and recognise at a glance, instead of a plain text list, and every screen can use the same small icon set.

## Context

- **Release:** v0.1, wave 7 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#73](./0073-ui-design-tokens-and-theme.md). Runs in parallel with [#74](./0074-ui-motion.md) and [#76](./0076-ui-cards-empty-states-inputs.md).
- **Files you own:** a new `pumpen-ui/src/icon.rs` (add `pub mod icon;` to `lib.rs` and one line to `style.rs`; these are the only edits allowed there) and `pumpen-web/src/screens/home.rs`. Edit no other task's file.
- Home today lists four rows (Start workout, Machines, Plans, Backup) in a `List`. All other screens stay as they are.
- [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md): component names, props and built-in text carry no domain words. The icon names describe the shape (`Dumbbell`, `Scan`, `List`, `Archive`, `Plus`, `Check`, `Back`, `Camera`), not the feature. The mapping from feature to icon is made in `home.rs`.
- No icon font and no new dependency: icons are inline SVG paths in Rust, drawn with `currentColor` so they follow the theme.

## Contract

- `Icon` component: `name` (an enum), `size` (small, medium, large), optional `label` for assistive technology (decorative when absent).
- `Tile` component in `icon.rs`: an icon above a label, with `on_press`, at least 96 px high, laid out by a `TileGrid` of two columns that adapts to the width.
- `home.rs` shows the four entries as tiles with icons and keeps the same navigation targets. The workout tile is the largest and first.

## Acceptance criteria

1. **Given** Home, **when** it is shown, **then** the four entries are tiles with an icon and a label, the workout tile first and widest. Check: phone
2. **Given** each tile, **when** tapped, **then** it opens the same screen as the old row. Check: phone
3. **Given** the light and the dark theme, **when** Home is shown, **then** icons and labels keep a contrast of at least 4.5:1. Check: phone
4. **Given** a decorative icon, **when** read by a screen reader, **then** it is skipped; **given** an icon with a `label`, **then** the label is read. Check: phone
5. **Given** `pumpen-ui`, **when** `icon.rs` is searched for domain words, **then** none are found in names, props or text. Check: review
6. **Given** `cargo clippy` and `trunk build --release`, **when** they run, **then** they pass with 0 warnings and the wasm size grows by no more than 8 kB. Check: test (CI)

## Out of scope

- Using icons in other screens (a later task can adopt `Icon` in list rows and buttons).
- Animated icons and a custom app icon (the PWA icons are task #22).

## Deviations

- `Tile` has an extra `wide` prop (spans the full grid row, primary colour); the grid uses `repeat(auto-fit, minmax(150px, 1fr))`, which gives two columns on a phone.
- `Tile` and `TileGrid` render `li` and `ul` so the grid is a list for assistive technology.
- Wasm size: release build grows by 5087 bytes (1221429 to 1226516) against `main`, under the 8 kB limit.
