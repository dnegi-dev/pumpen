# 0142 – UI: menu group, menu row, disclosure, toast, page title, tile detail, icons

| Field | Value |
| --- | --- |
| Issue | #142 |
| Related | [0140](0140-navigation-redesign.md) (design, sections named below), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The hub screens of the navigation redesign can be built from generic components, so no screen needs HTML tags or domain words.

## Context

Design: 0140, sections "New generic components in pumpen-ui" and "Visual and motion polish". Components: `MenuGroup`, `MenuRow` (title, optional value, icon, `on_press`, tone Normal or Danger, chevron), `Disclosure`, `Toast`, `PageTitle` with overline, an optional `detail` on `Tile`, and the icons ChevronRight, Pencil, Sliders, Tag, Copy, Trash, Timer, Palette, Info, Plates. Files: `pumpen-ui/src/menu.rs` (new), `feedback.rs`, `text.rs`, `icon.rs`, `lib.rs`, `style.rs`. Each module exports its own `CSS` const. Model: Sonnet. No screen changes in this task.

## Acceptance criteria

1. **Given** a `MenuRow`, **when** it renders, **then** it is one button at least 48 px high with icon, title, muted truncated value and a chevron; with tone Danger it is red and has no chevron. Check: test
2. **Given** a `Disclosure`, **when** it is toggled, **then** its content mounts only when open and `aria-expanded` follows. Check: test
3. **Given** a `Toast` message, **when** it is set, **then** it shows with `role="status"` above the bar and fades after the duration; it sits below the `Dialog` layer. Check: test
4. **Given** the new components, **when** their names, props and texts are read, **then** they contain no domain words. Check: test
5. **Given** reduced motion or Motion Off, **when** a row is pressed or a disclosure toggled, **then** nothing animates. Check: phone

## Out of scope

- Using the components in any screen (the follow-up tasks do that).
- New design tokens.

## Deviations

- The `Disclosure` content fades and slides in over 160 ms instead of animating its height, because the content is not mounted while closed. The chevron turns 90 degrees as designed.
- Motion Off in Settings only controls the screen transition; the row and disclosure animations follow `prefers-reduced-motion` (like every other press animation), so they are not switched off by Motion Off alone.
- The rows are 56 px high (the design) and the criterion's 48 px minimum holds.
