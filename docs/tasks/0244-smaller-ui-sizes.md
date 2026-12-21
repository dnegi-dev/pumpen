# 0244 – Settings: smaller UI sizes (50 % and 60 %)

| Field | Value |
| --- | --- |
| Issue | #244 |
| Related | [0221](0221-backup-reminder-and-font-sizes.md), [0222](0222-scroll-hint-and-full-screen.md) |

## Goal

The owner can make the whole interface smaller than today's smallest size, so more fits on the screen at once.

## Context

`UiScale` in `pumpen-core/src/logging.rs` has the steps 70, 85, 100, 115, 130, 150, 175 and 200 percent ([0221](0221-backup-reminder-and-font-sizes.md)). The size is the root `font-size`; every size in the CSS is in `rem`, so text, controls and spacing shrink together (`set_ui_scale` in `pumpen-ui/src/layout.rs`). `restore_ui_scale` already accepts 50 to 200 percent. Settings → Display shows the steps as a `Choice`.

## Design

- **Steps:** `UiScale::STEPS` becomes 50, 60, 70, 85, 100, 115, 130, 150, 175 and 200 percent. The default stays 100.
- **Helpers:** `steps`, `step_index` and `clamped` follow the new list. The fall-back of `step_index` is the position of 100 percent (now 4), found by value, not by a fixed index. A saved value that is not a step snaps to the nearest one, as today.
- **Display setting:** the new steps show with the others. A line of caption text under the choice says that the smallest sizes make buttons small to tap; it shows only when 50 % or 60 % is selected.
- **Limits:** nothing else changes. Layouts that already use `rem` and `min-height` must not overlap or clip at 50 %; where a minimum width in `px` is found that makes a control wider than its text at 50 %, it moves to `rem`.

## Acceptance criteria

1. **Given** Settings → Display, **when** the choice is opened, **then** 50 % and 60 % are listed before 70 %. Check: phone
2. **Given** the choice is 50 %, **when** Home, Settings and the workout are open, **then** everything is smaller at once, nothing overlaps or is cut off, and the choice survives a restart. Check: phone
3. **Given** 50 % or 60 % is selected, **when** Display is open, **then** the caption about small buttons shows; **when** another size is selected, **then** it does not. Check: phone
4. **Given** a saved size that is not a step (for example 65), **when** the app starts, **then** the nearest step is used. Check: test
5. **Given** a fresh install, **when** the app starts, **then** the size is 100 % and its position in the list is found by value. Check: test
6. **Given** the scroll hint and the full-screen pages ([0222](0222-scroll-hint-and-full-screen.md)), **when** the size is 50 %, **then** Home and the workout still fill the screen and no fade shows when everything fits. Check: phone

## Out of scope

- A separate "compact" layout or denser lists.
- A free slider for the size.
- Sizes below 50 %.

## Deviations

One `px` minimum was found and moved to `rem`: the icon grid column minimum in `pumpen-ui/src/icon.rs` (150 px, now 9.5 rem). Nothing else deviates.
